//! Shared test helpers for dual-repo integration tests.
//!
//! Provides a `Fixture` that wraps `crate::init::init`
//! plus a per-process unique-tempdir helper so parallel tests don't
//! collide. Lifted out of the `sync` test module (originally inline at
//! `sync.rs:521-560`) so `push`'s tests (0.37.0) and any future
//! subcommand's tests can sit on the same harness without
//! copy-paste drift.
//!
//! Test-only: the whole module is gated at its declaration site via
//! `#[cfg(test)] mod test_helpers;`.

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

use crate::common::write_file;
use crate::config::RepoSelector;
use crate::context::Context;
use crate::init::{InitArgs, InitParams, init};
use crate::options_flags::account::AccountOption;
use crate::options_flags::config::ConfigOption;
use crate::options_flags::por::PorFlag;
use crate::options_flags::provision_bundle::ProvisionOptionFlagBundle;
use crate::options_flags::repo::RepoOption;
use crate::test_tmp_root::{resolve_tmp_root, should_keep_tempdir};

/// A markdown config's keys as the carrier reads them once every
/// commented assignment is uncommented, which is what a user editing
/// the file does one key at a time.
pub fn config_keys_uncommented(rendered: &str) -> std::collections::HashMap<String, String> {
    let is_assignment = |l: &str| {
        l.split_once(" = ").is_some_and(|(k, _)| {
            !k.is_empty() && k.chars().all(|c| c.is_ascii_alphanumeric() || c == '-')
        })
    };
    let text: String = rendered
        .lines()
        .map(|l| match l.strip_prefix("# ") {
            Some(rest) if is_assignment(rest) => format!("{rest}\n"),
            _ => format!("{l}\n"),
        })
        .collect();
    let toml = crate::md_fence::md_to_toml(&text).expect("the config's fences");
    crate::toml_simple::toml_parse(&toml).expect("each key set once")
}

/// A named acceptance fixture under the workspace's `[test]
/// fixtures` directory. An absent fixture panics, naming the path it
/// looked at and where the fixture comes from, so a test that needs
/// one fails rather than passing on nothing. The tests that call this
/// are `#[ignore]`, so a bare clone's `cargo test` skips them with
/// the reason and the full validation runs them with
/// `--include-ignored`.
///
/// - The directory comes from this crate's own `.vc-config.md`,
///   resolved relative to the manifest dir, never from the current
///   directory, so the harness's cwd does not matter.
/// - A fixture is a dual workspace laid out as `vc-x1 clone` lays
///   one out, its README listing the relationships its tests assert
///   and `relationships.json` carrying them.
pub fn fixture(name: &str) -> PathBuf {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let cfg = crate::config_md::load(root)
        .expect("load this crate's own config")
        .expect("this crate has a .vc-config.md");
    let Some(dir) = crate::toml_simple::toml_get(&cfg.map, "test.fixtures") else {
        panic!("fixture {name}: no [test] fixtures key in .vc-config.md names the directory");
    };
    let path = crate::common::resolve_repo_path(root, dir).join(name);
    if !path.join(".jj").is_dir() {
        panic!(
            "fixture {name} absent at {}: `[test] fixtures` in .vc-config.md names the \
             directory, and `python3 support/fixtures/build-{name}.py {dir} --local` builds \
             the fixture there",
            path.display()
        );
    }
    path
}

/// Per-process counter so same-nanosecond tempdir collisions yield
/// distinct paths when tests run in parallel.
static COUNTER: AtomicU64 = AtomicU64::new(0);

/// Fresh `Context` for op-level tests: default user config, no
/// sessions open, and no tty. Matches the production shape of one
/// `Context` per invocation without reading the developer's real
/// config or the terminal `cargo test` may have been run from.
pub fn test_ctx() -> Context {
    let mut ctx = Context::new(crate::config::UserConfig::default());
    ctx.stdin_is_tty = false;
    ctx
}

/// Run `jj <args> -R <repo>` in a test, asserting success and
/// returning trimmed stdout.
///
/// The one copy: the per-module variants migrated here at
/// 0.73.0-4 (the DRY-facade cycle's test-dedup step). Spawns
/// directly rather than calling `crate::jj` so test inspection
/// stays independent of the facade under test.
pub fn jj_ok(repo: &Path, args: &[&str]) -> String {
    // Register entry 4 (clippy.toml): test helpers spawn the real
    // installed jj for fixture setup and interop verification,
    // deliberately independent of the facade under test.
    #[allow(clippy::disallowed_methods)]
    let out = std::process::Command::new("jj")
        .args(args)
        .arg("-R")
        .arg(repo)
        .output()
        .expect("spawn jj");
    assert!(
        out.status.success(),
        "jj {args:?} failed in {}: {}",
        repo.display(),
        String::from_utf8_lossy(&out.stderr)
    );
    String::from_utf8_lossy(&out.stdout).trim().to_string()
}

/// Run `jj <args>` with `cwd` as the working directory (no `-R`),
/// asserting success and returning trimmed stdout. For fixture setup
/// whose repo does not exist yet (e.g. `jj git clone` making a
/// "second machine" copy).
pub fn jj_ok_at(cwd: &Path, args: &[&str]) -> String {
    // Register entry 4 (clippy.toml): test helpers, see `jj_ok`.
    #[allow(clippy::disallowed_methods)]
    let out = std::process::Command::new("jj")
        .args(args)
        .current_dir(cwd)
        .output()
        .expect("spawn jj");
    assert!(
        out.status.success(),
        "jj {args:?} failed in {}: {}",
        cwd.display(),
        String::from_utf8_lossy(&out.stderr)
    );
    String::from_utf8_lossy(&out.stdout).trim().to_string()
}

/// Run `git <args>` in `cwd`, asserting success and returning
/// trimmed stdout. Interop verification: reading with the real git what
/// our writes produced on the colocated side.
pub fn git_ok(cwd: &Path, args: &[&str]) -> String {
    // Register entry 4 (clippy.toml): test helpers, see `jj_ok`.
    #[allow(clippy::disallowed_methods)]
    let out = std::process::Command::new("git")
        .args(args)
        .current_dir(cwd)
        .output()
        .expect("spawn git");
    assert!(
        out.status.success(),
        "git {args:?} failed in {}: {}",
        cwd.display(),
        String::from_utf8_lossy(&out.stderr)
    );
    String::from_utf8_lossy(&out.stdout).trim().to_string()
}

/// 12-character commit id of `rev` (test inspection).
pub fn cid(repo: &Path, rev: &str) -> String {
    jj_ok(
        repo,
        &["log", "-r", rev, "--no-graph", "-T", "commit_id.short(12)"],
    )
}

/// 12-character change id of `rev` (test inspection).
pub fn chid(repo: &Path, rev: &str) -> String {
    jj_ok(
        repo,
        &["log", "-r", rev, "--no-graph", "-T", "change_id.short(12)"],
    )
}

/// Full description of `rev` (test inspection).
pub fn description(repo: &Path, rev: &str) -> String {
    jj_ok(repo, &["log", "-r", rev, "--no-graph", "-T", "description"])
}

/// Build a unique tempdir path for a test fixture.
///
/// Combines a nanosecond timestamp with a per-process atomic counter
/// so parallel tests and same-nanosecond collisions both yield
/// distinct paths. Prefix is `vc-x1-test-<tag>-<ts>-<n>` so callers
/// from different subcommand tests stay discoverable in `$TMPDIR`.
pub fn unique_base(tag: &str) -> PathBuf {
    let ts = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0); // OK: clock error -> 0 is harmless for unique tempdir naming
    let n = COUNTER.fetch_add(1, Ordering::SeqCst);
    resolve_tmp_root().join(format!("vc-x1-test-{tag}-{ts}-{n}"))
}

/// Owned dual-repo fixture with RAII cleanup.
///
/// Builds a fresh throwaway dual-repo set under a unique tempdir
/// by driving `init::init` with a path TARGET and `--repo
/// local=<base>` (so config lookup is skipped via the
/// resolve_repo short-circuit). `create_symlink=false` suppresses
/// the `~/.claude/projects/` side effect. Exposes the two repo
/// paths (`work` and `work/.agent-session`). The tempdir tree is removed
/// when the value is dropped, so a panicking test still cleans up
/// after itself.
pub struct Fixture {
    /// Root tempdir that owns both repos and their bare-git remotes.
    pub base: PathBuf,
    /// Work repo path (`<base>/work`).
    pub work: PathBuf,
    /// Bot repo path (`<base>/work/.agent-session`).
    pub bot: PathBuf,
}

impl Fixture {
    /// Build a fresh fixture in a unique tempdir.
    pub fn new(tag: &str) -> Self {
        Self::new_opts(tag, false)
    }

    /// Build a fresh fixture with optional pending changes.
    ///
    /// - `with_pending`: after init, write a small file into each
    ///   repo so `@` carries uncommitted changes (useful for
    ///   squash-push / push tests).
    pub fn new_opts(tag: &str, with_pending: bool) -> Self {
        let base = unique_base(tag);
        // init refuses to reuse an existing project_dir, so `base`
        // must not exist yet. `unique_base` already guarantees that.
        //
        // Path TARGET = `<base>/work` (workspace destination), and
        // the basename ("work") becomes the repo name. `--repo local=<base>`
        // sets the bare-repo parent so the layout mirrors the old
        // `--repo-local <base>` + NAME=`work` shape:
        //   <base>/work/                  (work repo)
        //   <base>/work/.agent-session/   (bot repo)
        //   <base>/remote-work.git        (work bare origin)
        //   <base>/remote-work.agent-session.git (bot bare origin)
        let work_path = base.join("work");
        let args = InitArgs {
            target: work_path.to_string_lossy().into_owned(),
            local_remotes: None,
            name: None,
            account: AccountOption::default(),
            repo: RepoOption {
                value: Some(RepoSelector {
                    category: "local".to_string(),
                    value: Some(base.to_string_lossy().into_owned()),
                }),
            },
            por: PorFlag::default(),
            provision: ProvisionOptionFlagBundle::default(),
            config: ConfigOption::default(),
            adopt: false,
            upstream: None,
            no_url_trailer: false,
            agent_dir: None,
            agent_repo: None,
            agent_suffix: None,
            set: crate::init::set::SetOptions::default(),
            defaults: crate::config_cmd::DefaultsArg {
                defaults: Some(crate::config_cmd::Defaults::Passive),
            },
        };
        let ctx = Context::load().expect("load user config for test fixture");
        let mut params = InitParams::from(&args);
        params.create_symlink = false;
        init(&ctx, &params).expect("build test fixture via init");

        let work = base.join("work");
        let bot = work.join(crate::init::DEFAULT_AGENT_DIR);

        if with_pending {
            write_file(&work.join("TODO.md"), "# TODO\n- first feature\n")
                .expect("write pending TODO.md");
            write_file(
                &bot.join("session-notes.md"),
                "# Session notes\n- simulated pending work\n",
            )
            .expect("write pending session-notes.md");
        }

        Fixture { base, work, bot }
    }

    /// Convenience: return both repo paths as a `Vec<PathBuf>`
    /// suitable for `sync_repos` (or any other `&[PathBuf]` API).
    pub fn repos(&self) -> Vec<PathBuf> {
        vec![self.work.clone(), self.bot.clone()]
    }
}

impl Drop for Fixture {
    /// Remove the fixture tree on drop. Best-effort: a failure here
    /// doesn't fail the test. Suppressed when `$VC_X1_TEST_KEEP` is
    /// set: see `test_tmp_root::should_keep_tempdir`.
    fn drop(&mut self) {
        if should_keep_tempdir() {
            eprintln!("VC_X1_TEST_KEEP set; preserving {}", self.base.display());
        } else {
            let _ = fs::remove_dir_all(&self.base);
        }
    }
}

/// Owned single-repo (POR) fixture with RAII cleanup.
///
/// Sibling of `Fixture` for `--por` flows. Drives
/// `init::init` with `por: true` and a path TARGET, where
/// `--repo local=<base>` steers the bare origin to
/// `<base>/remote.git` (vs. dual's `remote-work.git` /
/// `remote-work.agent-session.git`). No agent peer, no symlink.
///
/// Field shape differs from `Fixture` (there is no `bot` peer
/// path), so it's a distinct type rather than an `Option<PathBuf>`
/// on `Fixture` (the latter would force every dual-using caller to
/// `.unwrap()` or pattern-match).
pub struct FixturePor {
    /// Root tempdir that owns the repo and its bare-git remote.
    pub base: PathBuf,
    /// POR repo path (`<base>/work`).
    pub work: PathBuf,
}

impl FixturePor {
    /// Build a fresh POR fixture in a unique tempdir.
    pub fn new(tag: &str) -> Self {
        Self::new_with_config(tag, None)
    }

    /// Build a fresh POR fixture, threading `config` through to
    /// `InitArgs` for `--config` variant testing.
    pub fn new_with_config(tag: &str, config: Option<String>) -> Self {
        let base = unique_base(tag);
        // Path TARGET = `<base>/work`, whose basename ("work")
        // becomes the repo name. `--repo local=<base>` sets the bare-repo
        // parent, producing the layout:
        //   <base>/work/        (POR repo)
        //   <base>/remote.git   (bare origin)
        let work_path = base.join("work");
        let args = InitArgs {
            target: work_path.to_string_lossy().into_owned(),
            local_remotes: None,
            name: None,
            account: AccountOption::default(),
            repo: RepoOption {
                value: Some(RepoSelector {
                    category: "local".to_string(),
                    value: Some(base.to_string_lossy().into_owned()),
                }),
            },
            por: PorFlag {
                scope: Some(crate::options_flags::scope::RepoScope::Por),
            },
            provision: ProvisionOptionFlagBundle::default(),
            config: ConfigOption { value: config },
            adopt: false,
            upstream: None,
            no_url_trailer: false,
            agent_dir: None,
            agent_repo: None,
            agent_suffix: None,
            set: crate::init::set::SetOptions::default(),
            defaults: crate::config_cmd::DefaultsArg {
                defaults: Some(crate::config_cmd::Defaults::Passive),
            },
        };
        let ctx = Context::load().expect("load user config for POR test fixture");
        let mut params = InitParams::from(&args);
        params.create_symlink = false;
        init(&ctx, &params).expect("build test fixture via init (POR)");

        let work = base.join("work");
        FixturePor { base, work }
    }
}

impl Drop for FixturePor {
    /// Remove the fixture tree on drop. Best-effort: a failure here
    /// doesn't fail the test. Suppressed when `$VC_X1_TEST_KEEP` is
    /// set: see `test_tmp_root::should_keep_tempdir`.
    fn drop(&mut self) {
        if should_keep_tempdir() {
            eprintln!("VC_X1_TEST_KEEP set; preserving {}", self.base.display());
        } else {
            let _ = fs::remove_dir_all(&self.base);
        }
    }
}

/// An absent fixture is a panic that names the path it looked at, so a
/// test that needs one can never pass on nothing. Needs no fixture
/// itself, so a bare clone runs it.
#[test]
#[should_panic(expected = "absent at")]
fn fixture_absent_panics_naming_the_path() {
    let _ = fixture("no-such-fixture");
}
