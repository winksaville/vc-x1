//! User-level config loaded from `~/.config/vc/config.toml`.
//!
//! Backs init's account/repo-target resolution. No magic
//! fallbacks: a missing file or missing key produces a
//! predictable error pointing at the exact key to set.
//!
//! Schema (multi-account, `.`-joined keys for compactness):
//!
//! ```toml
//! [default]
//! account = "home"      # default --account when absent
//! debug   = "trace"     # default --debug value when used without arg
//! local-remotes = "~/local-remotes"  # init --local-remotes' DIR when it names none
//!
//! [account.home]
//! repo.default          = "remote"                       # default --repo cat when absent
//! repo.category.remote  = "git@github.com:winksaville"   # value for --repo remote (no =val)
//! repo.category.local   = "~/test-fixtures"              # value for --repo local (no =val)
//!
//! [account.work]
//! repo.default          = "remote"
//! repo.category.remote  = "git@github.com:anthropic"
//! repo.category.local   = "/work/fixtures"
//! ```
//!
//! Three-layer resolution: see
//! `notes/chores/chores-08.md > User config (0.41.1-3, redesigned in 0.41.1-4)`:
//!
//! 1. account: CLI `--account` -> `[default].account` -> error.
//! 2. category: CLI `--repo <cat>` -> `[account.<a>.repo].default`
//!    -> error.
//! 3. value: CLI `--repo <cat>=<val>` ->
//!    `[account.<a>.repo.category].<cat>` -> error.
//!
//! Values are **literal targets**, not section-name pointers.
//! For built-in `category = "remote"` the value is a URL prefix
//! (init appends `/<NAME>.git`). For `category = "local"` it's
//! the parent dir for fixture bare repos.
//!
//! `-3` shipped a flat first-cut (`[default] repo-remote-provider`,
//! `[github] owner`). `-4` is the redesign before any consumer
//! is wired in. `-5` (init reshape) is the first consumer.

use crate::logging::VC;
use std::collections::HashMap;
use std::path::{Path, PathBuf};

use log::{debug, warn};

/// Per-account configuration.
///
/// - `repo_default`: `[account.<name>.repo].default`, the
///   category to use when `--repo` is absent.
/// - `repo_category`: `[account.<name>.repo.category]`, map
///   from category name (e.g. `"remote"`, `"local"`) to its
///   literal value (URL prefix, fixture parent dir, etc.).
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct AccountConfig {
    pub repo_default: Option<String>,
    pub repo_category: HashMap<String, String>,
}

/// Resolved user config.
///
/// All fields are optional or default-empty: absent file or
/// absent keys yield empty values. Consumers apply their own
/// errors at use time.
///
/// **Two write modes** for repo defaults:
/// - **Top-level `[repo]`**: single-account shorthand. Sits in
///   `top_level_repo`. Used when neither `--account` nor
///   `[default].account` resolves to a known account.
/// - **`[account.<name>]`**: multi-account. Sits in `accounts`.
///   Selected by `--account` CLI or `[default].account`.
///
/// Mixing both is rejected at load time (ambiguous which one
/// init should consult).
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct UserConfig {
    /// `[default].account`: default account when `--account`
    /// is absent.
    pub default_account: Option<String>,

    /// `[default].debug`: default value when `--debug` is used
    /// without an argument. (Reserved, but not currently consumed.)
    pub default_debug: Option<String>,

    /// `[default].local-remotes`: the directory `init
    /// --local-remotes` puts its bare remotes in when the flag names
    /// none, `~` and `$VAR` expanded as a path given there is.
    pub default_local_remotes: Option<String>,

    /// `[config.current].scope`, `[config.default].scope`,
    /// `[config.merge].scope`, `[config.show].scope`, and
    /// `[config.check].scope`: the scope
    /// each verb takes without `-s` or a path, a config scope, the
    /// workspace's own key winning
    /// ([`crate::config_cmd::configured_scope`]).
    pub config_current_scope: Option<String>,
    pub config_default_scope: Option<String>,
    pub config_merge_scope: Option<String>,
    pub config_show_scope: Option<String>,
    /// `[config].defaults`: `active` or `passive`, how a written
    /// config shows a key it does not set
    /// ([`crate::config_cmd::resolve_defaults`]).
    pub config_defaults: Option<String>,
    pub config_check_scope: Option<String>,

    /// Top-level `[repo]`: single-account shorthand. `Some`
    /// only when the file has top-level `repo.*` keys and no
    /// `[account.*]` sections.
    pub top_level_repo: Option<AccountConfig>,

    /// Per-account configuration, keyed by account name.
    pub accounts: HashMap<String, AccountConfig>,

    /// `[agent-session].items`: comma-separated default item list
    /// for `agent-session` (e.g. `"headers,user,assistant,tool,summary"`).
    /// Parsed and validated by the agent-session op, not here.
    pub bot_session_items: Option<String>,

    /// `[agent-session].result-lines`: default `--result-lines`
    /// value (max lines shown per tool result, or 0 for unlimited).
    pub bot_session_result_lines: Option<usize>,

    /// `[agent-session].col-width`: default `--col-width` value
    /// (first-column width in the field-inventory views).
    pub bot_session_col_width: Option<usize>,
}

/// Parse a config key's string value to `usize`.
///
/// - Absent key -> `Ok(None)`.
/// - Present but unparseable -> `Err` naming the key and value
///   (malformed config is fatal, not silently ignored).
fn parse_usize_key(
    map: &HashMap<String, String>,
    key: &str,
) -> Result<Option<usize>, Box<dyn std::error::Error>> {
    match map.get(key) {
        None => Ok(None),
        Some(s) => s
            .parse::<usize>()
            .map(Some)
            .map_err(|e| format!("config key {key:?}: invalid usize {s:?}: {e}").into()),
    }
}

/// CLI selector for `--repo <cat>[=<val>]`.
///
/// - `--repo` absent -> `None`.
/// - `--repo <cat>` -> `Some({ category: cat, value: None })`.
/// - `--repo <cat>=<val>` -> `Some({ category: cat, value: Some(val) })`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RepoSelector {
    pub category: String,
    pub value: Option<String>,
}

/// Path to the user config file in use, whether or not there is one.
///
/// - Honors `$XDG_CONFIG_HOME` if set (XDG Base Directory spec).
/// - Falls back to `$HOME/.config`.
/// - Errors if neither variable is set.
/// - The one in the old place, when it is the only one ([`Places`]).
pub fn config_path() -> Result<PathBuf, Box<dyn std::error::Error>> {
    Ok(Places::under(&config_home()?).in_use().to_path_buf())
}

/// The user's config directory, the one [`config_path`] is under.
fn config_home() -> Result<PathBuf, Box<dyn std::error::Error>> {
    let base = if let Some(xdg) = std::env::var_os("XDG_CONFIG_HOME") {
        PathBuf::from(xdg)
    } else if let Some(home) = std::env::var_os("HOME") {
        PathBuf::from(home).join(".config")
    } else {
        return Err("neither $XDG_CONFIG_HOME nor $HOME is set".into());
    };
    Ok(base)
}

/// Where the user config is, and where it was before 0.87.22, when the
/// command was `vc-x1`. The two are never joined.
struct Places {
    new: PathBuf,
    old: PathBuf,
}

impl Places {
    /// The two under `home`, the user's config directory.
    fn under(home: &Path) -> Self {
        let file = |name: &str| home.join(name).join("config.toml");
        Self {
            new: file("vc"),
            old: file("vc-x1"),
        }
    }

    /// Whether the old file is the only one.
    fn only_old(&self) -> bool {
        !self.new.exists() && self.old.exists()
    }

    /// The file to read: the new one, or the old one when it is the only
    /// one, so an upgrade loses no setting.
    fn in_use(&self) -> &Path {
        match self.only_old() {
            true => &self.old,
            false => &self.new,
        }
    }

    /// What to say when the old file is the only one, else `None`.
    fn warning(&self) -> Option<String> {
        let (new, old) = (self.new.display(), self.old.display());
        let dir = self.new.parent().unwrap_or(&self.new).display(); // OK: `under` gives it a parent
        self.only_old().then(|| {
            format!(
                "the user config is read from its old place, '{old}', copy it to the new one:\n  \
                 mkdir -p '{dir}' && cp '{old}' '{new}'"
            )
        })
    }
}

/// The way past a missing account: a URL target needs no config at
/// all, and else the user config's path and the least section that
/// names an account, `name` in place.
fn account_help(name: &str) -> String {
    let path = config_path()
        .map(|p| p.display().to_string())
        .unwrap_or_else(|_| "~/.config/vc/config.toml".to_string()); // OK: the path is only shown
    format!(
        "A URL target, `{VC} init git@github.com:<owner>/<repo>.git`, needs no config. Else \
         the user config is {path}, and the least account is:\n\n  [account.{name}]\n  \
         repo.default = \"remote\"\n  repo.category.remote = \"git@github.com:<owner>\""
    )
}

/// Load the user config from the default location.
///
/// - Missing file -> empty `UserConfig`.
/// - Malformed file -> fatal error.
/// - A file in the old place alone is read, and warned of once a run
///   ([`Places`]).
pub fn load() -> Result<UserConfig, Box<dyn std::error::Error>> {
    static WARNED: std::sync::Once = std::sync::Once::new();
    if let Some(message) = Places::under(&config_home()?).warning() {
        WARNED.call_once(|| warn!("{message}"));
    }
    load_from(&config_path()?)
}

/// Load the user config from an explicit path.
///
/// - Missing file -> empty `UserConfig`.
/// - Malformed file -> fatal error (propagated from the loader).
/// - Unknown sections / keys are silently ignored
///   (forward-compatible with future schema additions).
pub fn load_from(path: &Path) -> Result<UserConfig, Box<dyn std::error::Error>> {
    if !path.exists() {
        debug!(
            "config: file not found at {}, using empty UserConfig",
            path.display()
        );
        return Ok(UserConfig::default());
    }
    debug!("config: loading from {}", path.display());
    let map = crate::config_md::load_file(path)?;

    let mut cfg = UserConfig {
        default_account: map.get("default.account").cloned(),
        default_debug: map.get("default.debug").cloned(),
        default_local_remotes: map.get("default.local-remotes").cloned(),
        config_current_scope: map.get("config.current.scope").cloned(),
        config_default_scope: map.get("config.default.scope").cloned(),
        config_merge_scope: map.get("config.merge.scope").cloned(),
        config_show_scope: map.get("config.show.scope").cloned(),
        config_defaults: map.get("config.defaults").cloned(),
        config_check_scope: map.get("config.check.scope").cloned(),
        top_level_repo: None,
        accounts: HashMap::new(),
        bot_session_items: map.get("agent-session.items").cloned(),
        bot_session_result_lines: parse_usize_key(&map, "agent-session.result-lines")?,
        bot_session_col_width: parse_usize_key(&map, "agent-session.col-width")?,
    };

    let mut top_level = AccountConfig::default();
    let mut top_level_seen = false;

    // Walk all keys, and route `repo.*` to top-level, `account.<n>....`
    // to per-account.
    for (full_key, value) in &map {
        if let Some(suffix) = full_key.strip_prefix("repo.") {
            top_level_seen = true;
            apply_repo_subkey(&mut top_level, suffix, value);
            continue;
        }
        let Some(rest) = full_key.strip_prefix("account.") else {
            continue;
        };
        let Some((name, suffix)) = rest.split_once('.') else {
            continue;
        };
        let Some(repo_suffix) = suffix.strip_prefix("repo.") else {
            continue; // unknown sub-section under [account.<n>]
        };
        let account = cfg.accounts.entry(name.to_string()).or_default();
        apply_repo_subkey(account, repo_suffix, value);
    }

    if top_level_seen && !cfg.accounts.is_empty() {
        return Err(format!(
            "{}: mixing top-level [repo] with [account.*] is ambiguous, \
             remove top-level [repo] or move it under [account.<name>]",
            path.display()
        )
        .into());
    }
    if top_level_seen {
        cfg.top_level_repo = Some(top_level);
    }

    debug!(
        "config: parsed default_account={:?}, default_debug={:?}, top_level_repo={}, accounts={:?}",
        cfg.default_account,
        cfg.default_debug,
        cfg.top_level_repo.is_some(),
        cfg.accounts.keys().collect::<Vec<_>>(),
    );
    Ok(cfg)
}

/// Apply one `repo.*` sub-key (e.g. `default`, `category.remote`)
/// onto an `AccountConfig`. Used for both the top-level `[repo]`
/// path and the `[account.<n>.repo]` path.
fn apply_repo_subkey(account: &mut AccountConfig, suffix: &str, value: &str) {
    match suffix {
        "default" => {
            account.repo_default = Some(value.to_string());
        }
        s if let Some(cat) = s.strip_prefix("category.") => {
            account
                .repo_category
                .insert(cat.to_string(), value.to_string());
        }
        _ => {} // unknown sub-key, so ignore (forward-compat)
    }
}

/// Resolve `(category, value)` for an init invocation.
///
/// Three-step chain: each step has its own error message
/// pointing at the exact config key to set or CLI arg to pass.
///
/// - `account_override`: `Some(a)` from `--account a` CLI.
///   `None` falls back to `[default].account`.
/// - `repo_cli`: the parsed `--repo` selector (or `None` if
///   the flag was absent).
///
/// Fast path: when `repo_cli` provides both `category` and
/// `value` (`--repo <cat>=<val>`), the result is fully
/// determined by the CLI. No account or category lookup is
/// needed and account-related errors are skipped. This makes
/// config-less invocations (and test fixtures) work without a
/// `~/.config/vc/config.toml`.
pub fn resolve_repo(
    cfg: &UserConfig,
    account_override: Option<&str>,
    repo_cli: Option<&RepoSelector>,
) -> Result<(String, String), Box<dyn std::error::Error>> {
    // Fast path: `--repo <cat>=<val>` is fully self-contained.
    if let Some(sel) = repo_cli
        && let Some(val) = sel.value.as_ref()
    {
        debug!(
            "resolve_repo: short-circuit, explicit cat={} val={} (from --repo CLI)",
            sel.category, val
        );
        return Ok((sel.category.clone(), val.clone()));
    }

    // Step 1: pick the AccountConfig to use.
    //
    // - `--account` CLI -> must hit `cfg.accounts[name]`.
    // - `[default].account` -> must hit `cfg.accounts[that]`.
    // - Otherwise fall back to top-level `[repo]` (no account).
    // - Otherwise error.
    //
    // `account_label` is for error messages: section-name "<name>"
    // when an account was selected, "<top-level>" for the no-account
    // shorthand path.
    let (account, account_label, account_source) = match (account_override, &cfg.default_account) {
        (Some(name), _) => {
            let acct = cfg.accounts.get(name).ok_or_else(|| {
                format!(
                    "account '{name}' not found in config (no [account.{name}] section). {}",
                    account_help(name)
                )
            })?;
            (acct, name.to_string(), "--account CLI")
        }
        (None, Some(name)) => {
            let acct = cfg.accounts.get(name).ok_or_else(|| {
                format!(
                    "account '{name}' (from [default].account) not found in config \
                     (no [account.{name}] section). {}",
                    account_help(name)
                )
            })?;
            (acct, name.clone(), "[default].account")
        }
        (None, None) => match cfg.top_level_repo.as_ref() {
            Some(r) => (r, String::from("<top-level>"), "top-level [repo]"),
            None => {
                return Err(format!(
                    "no account specified; set [default].account, use --account <name>, or \
                     write a top-level [repo] section. {}",
                    account_help("<name>")
                )
                .into());
            }
        },
    };
    debug!(
        "resolve_repo: account = {} (from {})",
        account_label, account_source
    );

    // Step 2: category.
    let (category, category_source) = match repo_cli {
        Some(sel) => (sel.category.clone(), "--repo CLI".to_string()),
        None => {
            let cat = account.repo_default.clone().ok_or_else(|| {
                section_error(
                    &account_label,
                    "no default category",
                    "repo",
                    "default",
                    "use --repo <cat>",
                )
            })?;
            (cat, format!("[account.{account_label}.repo].default"))
        }
    };
    debug!(
        "resolve_repo: category = {} (from {})",
        category, category_source
    );

    // Step 3: value.
    let (value, value_source) = match repo_cli.and_then(|s| s.value.clone()) {
        Some(v) => (v, "--repo CLI value".to_string()),
        None => {
            let v = account
                .repo_category
                .get(&category)
                .cloned()
                .ok_or_else(|| {
                    section_error(
                        &account_label,
                        &format!("no value for --repo {category}"),
                        "repo.category",
                        &category,
                        &format!("--repo {category}=<val>"),
                    )
                })?;
            (
                v,
                format!("[account.{account_label}.repo.category].{category}"),
            )
        }
    };
    debug!("resolve_repo: value = {} (from {})", value, value_source);

    Ok((category, value))
}

/// Compose an error message for a missing-key case in `resolve_repo`.
///
/// Renders as `[account.<label>.<section_subpath>].<leaf>` for
/// named accounts and `[<section_subpath>].<leaf>` for the
/// top-level `[repo]` shorthand.
fn section_error(
    account_label: &str,
    msg: &str,
    section_subpath: &str,
    leaf: &str,
    cli_alt: &str,
) -> String {
    let section = if account_label == "<top-level>" {
        format!("[{section_subpath}]")
    } else {
        format!("[account.{account_label}.{section_subpath}]")
    };
    format!("{msg}; set {section}.{leaf} or use {cli_alt}")
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::Path;
    use std::sync::atomic::{AtomicU64, Ordering};
    use std::time::{SystemTime, UNIX_EPOCH};
    use std::{fs, path::PathBuf};

    use crate::test_tmp_root::{resolve_tmp_root, should_keep_tempdir};

    /// Per-process counter so same-nanosecond tempdir collisions
    /// yield distinct paths when tests run in parallel.
    static COUNTER: AtomicU64 = AtomicU64::new(0);

    /// RAII tempdir for `config` tests, sibling of `Fixture` /
    /// `FixturePor` / `CliFixture`, scaled to the much smaller
    /// "write a config.toml and parse it" use case. Replaces the
    /// pre-0.41.1-6.4 `cfg_tempdir(tag) -> PathBuf` helper, which
    /// had no `Drop` and leaked one dir per test invocation.
    ///
    /// Uses the shared `resolve_tmp_root` (`$VC_X1_TEST_TMPDIR` ->
    /// `std::env::temp_dir()`) and honors `should_keep_tempdir()`
    /// (`$VC_X1_TEST_KEEP`) so the same env-var knobs control all
    /// fixture types uniformly.
    struct CfgTempDir {
        dir: PathBuf,
    }

    impl CfgTempDir {
        fn new(tag: &str) -> Self {
            let ts = SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .map(|d| d.as_nanos())
                .unwrap_or(0); // OK: clock error -> 0 is harmless for unique tempdir naming
            let n = COUNTER.fetch_add(1, Ordering::SeqCst);
            let dir = resolve_tmp_root().join(format!("vc-x1-cfg-{tag}-{ts}-{n}"));
            fs::create_dir_all(&dir).expect("mkdir cfg tempdir");
            Self { dir }
        }

        fn dir(&self) -> &Path {
            &self.dir
        }
    }

    impl Drop for CfgTempDir {
        fn drop(&mut self) {
            if should_keep_tempdir() {
                eprintln!("VC_X1_TEST_KEEP set; preserving {}", self.dir.display());
            } else {
                let _ = fs::remove_dir_all(&self.dir);
            }
        }
    }

    /// Write `contents` to `<dir>/config.toml`. Returns the
    /// `CfgTempDir` guard alongside the file path so callers can
    /// keep the guard alive for the test's scope.
    fn write_cfg(tag: &str, contents: &str) -> (CfgTempDir, PathBuf) {
        let cfg = CfgTempDir::new(tag);
        let path = cfg.dir().join("config.toml");
        fs::write(&path, contents).unwrap();
        (cfg, path)
    }

    /// A config in the old place alone is the one in use, with a warning
    /// that names the command that copies it. One in the new place is
    /// used whether or not there is an old one, and says nothing.
    #[test]
    fn a_config_in_the_old_place_alone_is_used() {
        let home = CfgTempDir::new("old-place");
        let write = |name: &str| {
            let dir = home.dir().join(name);
            fs::create_dir_all(&dir).expect("mkdir");
            fs::write(dir.join("config.toml"), "").expect("write");
        };
        let places = Places::under(home.dir());
        assert_eq!(places.in_use(), places.new, "none in either place");
        assert_eq!(places.warning(), None);
        write("vc-x1");
        assert_eq!(places.in_use(), places.old);
        let said = places.warning().expect("the old one alone");
        assert!(said.contains("&& cp '"), "{said}");
        write("vc");
        assert_eq!(places.in_use(), places.new, "one in each");
        assert_eq!(places.warning(), None);
    }

    /// `Drop` removes the tempdir on success: keep the path
    /// outside the inner scope, drop the guard, and verify the
    /// directory is gone. Pins the leak fix that landed in
    /// 0.41.1-6.4.
    #[test]
    fn cfg_tempdir_drop_cleans_up() {
        let path: PathBuf;
        {
            let cfg = CfgTempDir::new("drop-cleanup");
            path = cfg.dir().to_path_buf();
            assert!(path.exists(), "tempdir must exist while guard is alive");
        }
        assert!(
            !path.exists(),
            "tempdir must be removed after CfgTempDir drops, got: {}",
            path.display()
        );
    }

    #[test]
    fn missing_file_returns_default() {
        let cfg = CfgTempDir::new("missing");
        let path = cfg.dir().join("nonexistent.toml");
        let parsed = load_from(&path).unwrap();
        assert_eq!(parsed, UserConfig::default());
    }

    #[test]
    fn empty_file_returns_default() {
        let (_cfg, path) = write_cfg("empty", "");
        let cfg = load_from(&path).unwrap();
        assert_eq!(cfg, UserConfig::default());
    }

    /// Every key `load_from` reads by name is declared in the schema
    /// with the user config among its homes, so a key cannot be read
    /// without a `vc-config.md` section, which `config check` and
    /// `config default -s user` take as the list of keys.
    #[test]
    fn every_key_the_loader_reads_is_declared() {
        let src = include_str!("config.rs");
        let start = src
            .find("pub fn load_from(")
            .expect("load_from is in config.rs"); // OK: a test
        let body = &src[start..];
        let body = &body[..body.find("\n}\n").expect("load_from ends")]; // OK: a test
        let mut read = Vec::new();
        for opener in ["map.get(\"", "parse_usize_key(&map, \""] {
            for (at, _) in body.match_indices(opener) {
                let rest = &body[at + opener.len()..];
                read.push(&rest[..rest.find('"').expect("a closing quote")]); // OK: a test
            }
        }
        assert!(
            read.len() >= 12,
            "the scan found the loader's keys: {read:?}"
        );
        for key in read {
            assert!(
                crate::config_schema::schema()
                    .iter()
                    .any(|k| k.path == key && k.homes.contains(&crate::config_schema::Home::User)),
                "`{key}` is read by load_from and has no user-home section in vc-config.md"
            );
        }
    }

    #[test]
    fn full_schema_parses() {
        let (_cfg, path) = write_cfg(
            "full",
            r#"[default]
account = "home"
debug   = "trace"
local-remotes = "~/local-remotes"

[account.home]
repo.default          = "remote"
repo.category.remote  = "git@github.com:winksaville"
repo.category.local   = "~/test-fixtures"

[account.work]
repo.default          = "remote"
repo.category.remote  = "git@github.com:anthropic"
repo.category.local   = "/work/fixtures"
"#,
        );
        let cfg = load_from(&path).unwrap();
        assert_eq!(cfg.default_account.as_deref(), Some("home"));
        assert_eq!(cfg.default_debug.as_deref(), Some("trace"));
        assert_eq!(
            cfg.default_local_remotes.as_deref(),
            Some("~/local-remotes")
        );
        assert_eq!(cfg.accounts.len(), 2);

        let home = cfg.accounts.get("home").expect("home account");
        assert_eq!(home.repo_default.as_deref(), Some("remote"));
        assert_eq!(
            home.repo_category.get("remote").map(String::as_str),
            Some("git@github.com:winksaville")
        );
        assert_eq!(
            home.repo_category.get("local").map(String::as_str),
            Some("~/test-fixtures")
        );

        let work = cfg.accounts.get("work").expect("work account");
        assert_eq!(work.repo_default.as_deref(), Some("remote"));
        assert_eq!(
            work.repo_category.get("remote").map(String::as_str),
            Some("git@github.com:anthropic")
        );
    }

    #[test]
    fn account_only_no_default_section() {
        // No [default]. One account. accounts populated, top-level None.
        let (_cfg, path) = write_cfg(
            "no-default",
            r#"[account.solo]
repo.default          = "remote"
repo.category.remote  = "git@github.com:wink"
"#,
        );
        let cfg = load_from(&path).unwrap();
        assert!(cfg.default_account.is_none());
        assert!(cfg.default_debug.is_none());
        assert_eq!(cfg.accounts.len(), 1);
        assert!(cfg.accounts.contains_key("solo"));
    }

    #[test]
    fn top_level_repo_shorthand() {
        // Single-account shorthand: top-level [repo], no [account.*].
        let (_cfg, path) = write_cfg(
            "top-level",
            r#"[repo]
default          = "remote"
category.remote  = "git@github.com:wink"
category.local   = "~/test-fixtures"
"#,
        );
        let cfg = load_from(&path).unwrap();
        assert!(cfg.accounts.is_empty());
        let tl = cfg.top_level_repo.expect("top_level_repo populated");
        assert_eq!(tl.repo_default.as_deref(), Some("remote"));
        assert_eq!(
            tl.repo_category.get("remote").map(String::as_str),
            Some("git@github.com:wink")
        );
        assert_eq!(
            tl.repo_category.get("local").map(String::as_str),
            Some("~/test-fixtures")
        );
    }

    #[test]
    fn mixing_top_level_and_accounts_errors() {
        // Both top-level [repo] and [account.*] is ambiguous.
        let (_cfg, path) = write_cfg(
            "mixed",
            r#"[repo]
default = "remote"

[account.home]
repo.default = "remote"
"#,
        );
        let err = load_from(&path).unwrap_err().to_string();
        assert!(err.contains("mixing top-level [repo]"), "got: {err}");
    }

    #[test]
    fn bot_session_items_parses() {
        let (_cfg, path) = write_cfg(
            "agent-session",
            r#"[agent-session]
items = "user,summary"
"#,
        );
        let cfg = load_from(&path).unwrap();
        assert_eq!(cfg.bot_session_items.as_deref(), Some("user,summary"));
    }

    #[test]
    fn bot_session_scalars_parse() {
        let (_cfg, path) = write_cfg(
            "agent-session-scalars",
            r#"[agent-session]
result-lines = 3
col-width = 40
"#,
        );
        let cfg = load_from(&path).unwrap();
        assert_eq!(cfg.bot_session_result_lines, Some(3));
        assert_eq!(cfg.bot_session_col_width, Some(40));
    }

    #[test]
    fn bot_session_scalar_bad_value_errors() {
        let (_cfg, path) = write_cfg(
            "agent-session-scalar-bad",
            r#"[agent-session]
col-width = "abc"
"#,
        );
        let err = load_from(&path).unwrap_err().to_string();
        assert!(err.contains("col-width"), "got: {err}");
    }

    #[test]
    fn unknown_keys_ignored() {
        // Forward-compat: unknown sections/sub-keys silently dropped.
        let (_cfg, path) = write_cfg(
            "unknown",
            r#"[account.home]
repo.category.remote = "git@github.com:wink"
repo.category.local  = "~/fixtures"
repo.unknown-subkey  = "ignored"
[future-section]
some-key = "ignored"
"#,
        );
        let cfg = load_from(&path).unwrap();
        let home = cfg.accounts.get("home").unwrap();
        assert_eq!(home.repo_category.len(), 2);
    }

    // ---------- resolve_repo ----------

    fn cfg_with_two_accounts() -> UserConfig {
        let home = AccountConfig {
            repo_default: Some("remote".into()),
            repo_category: HashMap::from([
                ("remote".into(), "git@github.com:winksaville".into()),
                ("local".into(), "~/test-fixtures".into()),
            ]),
        };
        let work = AccountConfig {
            repo_default: Some("remote".into()),
            repo_category: HashMap::from([
                ("remote".into(), "git@github.com:anthropic".into()),
                ("local".into(), "/work/fixtures".into()),
            ]),
        };
        UserConfig {
            default_account: Some("home".into()),
            default_debug: None,
            default_local_remotes: None,
            config_current_scope: None,
            config_default_scope: None,
            config_merge_scope: None,
            config_show_scope: None,
            config_defaults: None,
            config_check_scope: None,
            top_level_repo: None,
            accounts: HashMap::from([("home".into(), home), ("work".into(), work)]),
            bot_session_items: None,
            bot_session_result_lines: None,
            bot_session_col_width: None,
        }
    }

    #[test]
    fn resolve_no_flags_uses_all_defaults() {
        let cfg = cfg_with_two_accounts();
        let (cat, val) = resolve_repo(&cfg, None, None).unwrap();
        assert_eq!(cat, "remote");
        assert_eq!(val, "git@github.com:winksaville");
    }

    #[test]
    fn resolve_account_override() {
        let cfg = cfg_with_two_accounts();
        let (cat, val) = resolve_repo(&cfg, Some("work"), None).unwrap();
        assert_eq!(cat, "remote");
        assert_eq!(val, "git@github.com:anthropic");
    }

    #[test]
    fn resolve_repo_cat_only() {
        let cfg = cfg_with_two_accounts();
        let sel = RepoSelector {
            category: "local".into(),
            value: None,
        };
        let (cat, val) = resolve_repo(&cfg, None, Some(&sel)).unwrap();
        assert_eq!(cat, "local");
        assert_eq!(val, "~/test-fixtures");
    }

    #[test]
    fn resolve_repo_cat_and_value() {
        let cfg = cfg_with_two_accounts();
        let sel = RepoSelector {
            category: "remote".into(),
            value: Some("git@gitlab.com:other".into()),
        };
        let (cat, val) = resolve_repo(&cfg, None, Some(&sel)).unwrap();
        assert_eq!(cat, "remote");
        assert_eq!(val, "git@gitlab.com:other");
    }

    #[test]
    fn resolve_account_combined_with_repo_cat() {
        let cfg = cfg_with_two_accounts();
        let sel = RepoSelector {
            category: "local".into(),
            value: None,
        };
        let (cat, val) = resolve_repo(&cfg, Some("work"), Some(&sel)).unwrap();
        assert_eq!(cat, "local");
        assert_eq!(val, "/work/fixtures");
    }

    #[test]
    fn resolve_step1_no_account() {
        let cfg = UserConfig::default();
        let err = resolve_repo(&cfg, None, None).unwrap_err().to_string();
        assert!(err.contains("[default].account"), "got: {err}");
    }

    #[test]
    fn resolve_explicit_value_short_circuits_empty_config() {
        // `--repo cat=val` is fully self-contained, works even with
        // an empty config (no account, no top-level repo).
        let cfg = UserConfig::default();
        let sel = RepoSelector {
            category: "local".into(),
            value: Some("/tmp/fixtures".into()),
        };
        let (cat, val) = resolve_repo(&cfg, None, Some(&sel)).unwrap();
        assert_eq!(cat, "local");
        assert_eq!(val, "/tmp/fixtures");
    }

    #[test]
    fn resolve_explicit_value_ignores_missing_account() {
        // Even with --account naming a missing account, the explicit
        // --repo cat=val short-circuits without consulting accounts.
        let cfg = UserConfig::default();
        let sel = RepoSelector {
            category: "remote".into(),
            value: Some("git@github.com:foo".into()),
        };
        let (cat, val) = resolve_repo(&cfg, Some("nope"), Some(&sel)).unwrap();
        assert_eq!(cat, "remote");
        assert_eq!(val, "git@github.com:foo");
    }

    #[test]
    fn resolve_account_not_in_config() {
        let cfg = cfg_with_two_accounts();
        let err = resolve_repo(&cfg, Some("missing"), None)
            .unwrap_err()
            .to_string();
        assert!(err.contains("[account.missing]"), "got: {err}");
    }

    #[test]
    fn resolve_step2_no_default_category() {
        let mut cfg = cfg_with_two_accounts();
        cfg.accounts.get_mut("home").unwrap().repo_default = None;
        let err = resolve_repo(&cfg, None, None).unwrap_err().to_string();
        assert!(err.contains("[account.home.repo].default"), "got: {err}");
    }

    #[test]
    fn resolve_step3_no_value_for_category() {
        let mut cfg = cfg_with_two_accounts();
        cfg.accounts.get_mut("home").unwrap().repo_category.clear();
        let sel = RepoSelector {
            category: "remote".into(),
            value: None,
        };
        let err = resolve_repo(&cfg, None, Some(&sel))
            .unwrap_err()
            .to_string();
        assert!(
            err.contains("[account.home.repo.category].remote"),
            "got: {err}"
        );
    }

    // ---------- top-level [repo] shorthand resolution ----------

    fn cfg_top_level() -> UserConfig {
        let tl = AccountConfig {
            repo_default: Some("remote".into()),
            repo_category: HashMap::from([
                ("remote".into(), "git@github.com:wink".into()),
                ("local".into(), "~/test-fixtures".into()),
            ]),
        };
        UserConfig {
            default_account: None,
            default_debug: None,
            default_local_remotes: None,
            config_current_scope: None,
            config_default_scope: None,
            config_merge_scope: None,
            config_show_scope: None,
            config_defaults: None,
            config_check_scope: None,
            top_level_repo: Some(tl),
            accounts: HashMap::new(),
            bot_session_items: None,
            bot_session_result_lines: None,
            bot_session_col_width: None,
        }
    }

    #[test]
    fn resolve_top_level_no_flags() {
        let cfg = cfg_top_level();
        let (cat, val) = resolve_repo(&cfg, None, None).unwrap();
        assert_eq!(cat, "remote");
        assert_eq!(val, "git@github.com:wink");
    }

    #[test]
    fn resolve_top_level_with_repo_cat() {
        let cfg = cfg_top_level();
        let sel = RepoSelector {
            category: "local".into(),
            value: None,
        };
        let (cat, val) = resolve_repo(&cfg, None, Some(&sel)).unwrap();
        assert_eq!(cat, "local");
        assert_eq!(val, "~/test-fixtures");
    }

    #[test]
    fn resolve_top_level_account_override_skips_top_level() {
        // Even with top-level [repo] present, --account forces the
        // account lookup path (no fallback). Account missing -> error.
        let cfg = cfg_top_level();
        let err = resolve_repo(&cfg, Some("home"), None)
            .unwrap_err()
            .to_string();
        assert!(err.contains("[account.home]"), "got: {err}");
    }

    #[test]
    fn resolve_top_level_step3_error_uses_bracket_form() {
        // Top-level shorthand error message uses [repo.category].<cat>
        // (no [account.*] prefix).
        let mut cfg = cfg_top_level();
        cfg.top_level_repo.as_mut().unwrap().repo_category.clear();
        let sel = RepoSelector {
            category: "remote".into(),
            value: None,
        };
        let err = resolve_repo(&cfg, None, Some(&sel))
            .unwrap_err()
            .to_string();
        assert!(err.contains("[repo.category].remote"), "got: {err}");
        assert!(!err.contains("[account."), "got: {err}");
    }
}
