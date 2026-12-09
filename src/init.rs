mod adopt;
mod params;
pub mod set;
mod steps;
pub use params::InitParams;

use std::path::{Path, PathBuf};

use clap::{Args, ValueHint};
use log::{debug, info, warn};

use crate::config::{self, UserConfig};
use crate::context::Context;
use crate::jj;
use crate::options_flags::account::AccountOption;
use crate::options_flags::config::{ConfigKind, ConfigOption};
use crate::options_flags::por::PorFlag;
use crate::options_flags::provision_bundle::ProvisionOptionFlagBundle;
use crate::options_flags::push_retry::PushRetryOptions;
use crate::options_flags::repo::RepoOption;
use crate::options_flags::scope::{Scope, Side};
use crate::repo_utils::{
    CrossRefSide, INITIAL_TITLE, OchidStrategy, commit_initial, cross_ref_ochids,
    prepare_local_repo,
};
use crate::subcommand::SubcommandRunner;
use crate::symlink;
use crate::url::{Target, derive_name, parse_target};

/// CLI args for `vc-x1 init`.
#[derive(Args, Debug)]
pub struct InitArgs {
    /// What to create: URL, path, or bare NAME, the one positional.
    ///
    /// - URL: `git@host:owner/name(.git)?`, `https://...(.git)?`,
    ///   used as-is, config not consulted.
    /// - Path: `./X`, `../X`, `/X`, `~/X`, `~`, `.`, `..`, is the
    ///   directory path, remote resolved via `--repo` chain.
    /// - Bare NAME: becomes NAME.git, remote resolved via
    ///   `--repo` chain.
    ///
    /// A slashed target with no path prefix (`owner/name`) is
    /// refused: it reads equally as a path and as the retired
    /// owner/name shorthand, so pass `./owner/name` or a URL.
    #[arg(
        value_name = "TARGET",
        value_hint = ValueHint::AnyPath,
        required_unless_present = "target_flag",
        verbatim_doc_comment
    )]
    pub target: Option<String>,

    /// Retired: a second positional, the old `TARGET NAME`, refused
    /// naming `--name`.
    #[arg(value_name = "RETIRED", hide = true, num_args = 0..)]
    pub retired: Vec<String>,

    /// Retired: `--target`, the target positional now, refused naming it.
    #[arg(long = "target", value_name = "TARGET", hide = true)]
    pub target_flag: Option<String>,

    /// Make the workspace's remotes bare repos on this machine, in
    /// DIR, so nothing leaves it: a test workspace, or one with no
    /// host yet.
    ///
    /// A bare `--local-remotes` takes DIR from the user config's
    /// `[default] local-remotes`, and is refused when that is unset,
    /// so no directory is made in a home unasked. The bare form goes
    /// after TARGET, or before another option, since a path after it
    /// is its DIR.
    ///
    /// The remotes are named by the repo, `<name>.git` and
    /// `<name>.agent-session.git`, so several workspaces share one
    /// DIR, and a name already there is refused. DIR is always a
    /// path, so `tmp/remotes` needs no `./`. Not with a URL target,
    /// or what names a remote. With `--adopt` the target is an
    /// existing repo or directory, an origin it has replaced by DIR
    /// and kept only by `--upstream`.
    #[arg(
        long = "local-remotes",
        value_name = "DIR",
        value_hint = ValueHint::AnyPath,
        num_args = 0..=1,
        verbatim_doc_comment
    )]
    pub local_remotes: Option<Option<String>>,

    /// Repo directory name override (URL form only).
    ///
    /// - URL form: repo created at `cwd/<NAME>` instead of the
    ///   URL-derived name.
    /// - Path / bare-NAME forms: error if given (TARGET already
    ///   names the repo).
    #[arg(long = "name", value_name = "NAME", verbatim_doc_comment)]
    pub name: Option<String>,

    /// `--account`: flatten of the shared [`AccountOption`] leaf.
    #[command(flatten)]
    pub account: AccountOption,

    /// `--repo`: flatten of the shared [`RepoOption`] leaf.
    /// Init's built-in categories: `remote` (a URL prefix init
    /// appends `/<NAME>.git` to) and `local` (parent dir for
    /// fixture bare repos). Meaningful only with Path or
    /// bare-NAME targets.
    #[command(flatten)]
    pub repo: RepoOption,

    /// `-s/--scope both|por`: flatten of the shared [`PorFlag`]
    /// leaf. `both` (default) -> dual workspace (work +
    /// `.agent-session/` agent repo), `por` -> plain single repo.
    #[command(flatten)]
    pub por: PorFlag,

    /// `--dry-run` + `--private` + `--push-retries` /
    /// `--push-retry-delay`: flatten of the shared
    /// [`ProvisionOptionFlagBundle`] bundle.
    #[command(flatten)]
    pub provision: ProvisionOptionFlagBundle,

    /// `--config none|<path>`: flatten of the shared
    /// [`ConfigOption`] leaf. Only meaningful with `-s por`,
    /// rejected at preflight when paired with the default dual
    /// shape. `.gitignore` is always written regardless of
    /// `--config`.
    #[command(flatten)]
    pub config: ConfigOption,

    /// Convert an existing TARGET into a dual workspace rather than
    /// refuse it.
    ///
    /// TARGET may be a plain directory, a repo with no workspace
    /// config, or a single-repo workspace. A dual workspace is
    /// refused, having nothing to grow.
    #[arg(long)]
    pub adopt: bool,

    /// With `--local-remotes` and `--adopt`, keep the adopted repo's old
    /// `origin` as the remote NAME [default NAME: upstream], where it
    /// is otherwise removed.
    ///
    /// The workspace's remotes are DIR either way, and nothing
    /// vc-x1 runs pushes to NAME, so it is there to fetch from. A NAME
    /// the repo already has is refused.
    #[arg(
        long,
        value_name = "NAME",
        num_args = 0..=1,
        default_missing_value = "upstream",
        requires_all = ["local_remotes", "adopt"],
        verbatim_doc_comment
    )]
    pub upstream: Option<String>,

    /// Stamp each initial commit's `ochid:` alone, with no `orepo:` link.
    /// A plain repo stamps no trailer, so it changes nothing there.
    #[arg(long)]
    pub no_url_trailer: bool,

    /// The agent repo's directory, one name inside the project
    /// directory [default: .agent-session]. Dual only.
    #[arg(long, value_name = "DIR", value_parser = parse_agent_dir)]
    pub agent_dir: Option<String>,

    /// The agent repo's full name on its remote. Dual only.
    ///
    /// Default: the work repo's name plus `--agent-suffix`.
    #[arg(long, value_name = "NAME", conflicts_with = "agent_suffix")]
    pub agent_repo: Option<String>,

    /// The suffix the work repo's name takes to name the agent
    /// repo on its remote, beginning with `.` or `-`
    /// [default: .agent-session]. Dual only.
    #[arg(
        long,
        value_name = "SUFFIX",
        allow_hyphen_values = true,
        value_parser = parse_agent_suffix
    )]
    pub agent_suffix: Option<String>,

    /// `--from`, `--file-set`, and `--custom`: flatten of
    /// [`set::SetOptions`], the file set the work repo starts from.
    #[command(flatten)]
    pub set: set::SetOptions,
}

/// Parse `--agent-dir`: one name inside the project directory.
///
/// One name, not a path, since the agent side's own config reaches
/// the work repo as `..`. `.git` and `.jj` are the work repo's own.
fn parse_agent_dir(s: &str) -> Result<String, String> {
    if s.is_empty() || s == "." || s == ".." || s.contains(['/', '\\']) {
        return Err(format!(
            "'{s}' is not one directory name inside the project (e.g. .agent-session)"
        ));
    }
    if s == ".git" || s == ".jj" {
        return Err(format!("'{s}' is the work repo's own directory"));
    }
    Ok(s.to_string())
}

/// Parse `--agent-suffix`: it must begin with `.` or `-` and carry
/// more than that one character, so the agent repo's name reads as
/// the work repo's with something added.
fn parse_agent_suffix(s: &str) -> Result<String, String> {
    if s.len() < 2 || !s.starts_with(['.', '-']) || s.contains(['/', ':']) {
        return Err(format!(
            "'{s}' must begin with '.' or '-' and name something after it (e.g. .agent-session)"
        ));
    }
    Ok(s.to_string())
}

/// Run an operation with retries, sleeping between attempts.
fn retry_op<T>(
    retry: &PushRetryOptions,
    mut op: impl FnMut() -> Result<T, Box<dyn std::error::Error>>,
) -> Result<T, Box<dyn std::error::Error>> {
    let mut last_err = String::new();
    for attempt in 1..=retry.push_retries {
        match op() {
            Ok(out) => {
                if attempt > 1 {
                    debug!("succeeded after {attempt} attempts");
                }
                return Ok(out);
            }
            Err(e) => {
                last_err = e.to_string();
                if attempt < retry.push_retries {
                    debug!(
                        "attempt {attempt}/{} failed: {last_err}",
                        retry.push_retries
                    );
                    debug!("retrying in {}s...", retry.push_retry_delay);
                    std::thread::sleep(std::time::Duration::from_secs(retry.push_retry_delay));
                }
            }
        }
    }
    Err(format!("failed after {} attempts: {last_err}", retry.push_retries).into())
}

use crate::common::write_file;

/// Default agent-repo directory a fresh init records and creates,
/// `--agent-dir` its override. Every *reader* resolves the dir from
/// `repos.agent`, so this is where a new workspace's default is
/// chosen. Not `.claude`, where the harness's bind mounts land.
pub(crate) const DEFAULT_AGENT_DIR: &str = ".agent-session";

/// Default suffix the work repo's name takes to name the agent repo
/// on its remote, `--agent-suffix` its override and `--agent-repo`
/// its replacement. A workspace's recorded `[remote] agent-repo`
/// wins over it, and its absence means this suffix too.
pub(crate) const DEFAULT_AGENT_SUFFIX: &str = ".agent-session";

/// Run `gh <args>`, returning trimmed stdout on success and the
/// stderr-carrying error on failure. The one spawn helper of the
/// forge's API: init's `gh auth status`, `gh repo view`, and `gh repo
/// create`, and `repo rename`'s `gh repo view` and `gh repo rename`.
///
/// Logs the command and its streams at `debug!`, the shape the
/// retired `common::run` gave these callers.
pub(crate) fn gh(args: &[&str], cwd: &Path) -> Result<String, Box<dyn std::error::Error>> {
    let args_str = args.join(" ");
    debug!("$ gh {args_str}");
    // Register entry 3 (clippy.toml): the gh provisioning of init
    // and repo rename. Creating or renaming a repo on GitHub is the
    // forge's REST API, not a version-control operation, and gh is
    // its authenticated client.
    #[allow(clippy::disallowed_methods)]
    let output = std::process::Command::new("gh")
        .args(args)
        .current_dir(cwd)
        .output()
        .map_err(|e| format!("failed to run gh: {e}"))?;
    let stdout = String::from_utf8_lossy(&output.stdout).trim().to_string();
    let stderr = String::from_utf8_lossy(&output.stderr).trim().to_string();
    if !stdout.is_empty() {
        debug!("{stdout}");
    }
    if !output.status.success() {
        return Err(format!("gh {args_str} failed: {stderr}").into());
    }
    if !stderr.is_empty() {
        debug!("{stderr}");
    }
    Ok(stdout)
}

/// Check if a GitHub repo exists.
fn gh_repo_exists(owner: &str, name: &str) -> Result<bool, Box<dyn std::error::Error>> {
    let full = format!("{owner}/{name}");
    Ok(gh(&["repo", "view", &full], Path::new(".")).is_ok())
}

/// Which shape of `.vc-config.md` to generate.
///
/// The `[repos]` registry's values are file-relative, so the two
/// sides of a dual workspace carry different blocks: the side
/// whose entry resolves to the config's own directory (`"."`)
/// names that side.
#[derive(Clone, Copy)]
pub(crate) enum ConfigRole<'a> {
    /// The work repo of a dual-repo workspace: `agent_dir` is the
    /// agent repo's directory and `agent_repo` its name on the
    /// remote, `None` rendering no `[remote]` table.
    DualWork {
        agent_dir: &'a str,
        agent_repo: Option<&'a str>,
    },
    /// The bot repo of a dual-repo workspace.
    DualBot,
    /// The sole repo in a single-repo (POR) workspace.
    WorkOnly,
}

/// Renders the header comment + active `[repos]` registry for a
/// generated config file, role-specific. The text is TOML, and
/// `render_vc_config` fences it.
fn render_workspace_header(role: ConfigRole) -> String {
    match role {
        ConfigRole::DualWork {
            agent_dir,
            agent_repo,
        } => {
            // The agent-repo's remote name is the work side's to
            // record: clone and sync read it from here, since at the
            // moment they need it there is no agent-repo to ask. It
            // gets a table of its own because `[repos]` registers
            // local paths and this is a remote name. A `None` name
            // omits the table, which clone reads as a name derived
            // from `agent_dir` (see `crate::url::derive_agent_repo`).
            let remote_table = match agent_repo {
                Some(name) => format!("\n[remote]\nagent-repo = \"{name}\"\n"),
                None => String::new(),
            };
            format!(
                r#"# vc-config: Vibe Coding workspace configuration
#
# [repos] is the workspace's repo registry: work and bot are paths
# relative to this file's directory (absolute allowed, discouraged).
# The entry that resolves to this config's own directory names the
# side: work = "." makes this the work repo.
#
# [remote] holds remote names rather than paths. agent-repo is the
# agent-repo's name on its remote, the last URL segment only, since
# the owner and the host come from the work repo's own remote.

[repos]
work = "."
agent = "{agent_dir}"
{remote_table}"#
            )
        }
        ConfigRole::DualBot => r#"# vc-config: Vibe Coding workspace configuration
#
# [repos] is the workspace's repo registry: work and bot are paths
# relative to this file's directory (absolute allowed, discouraged).
# The entry that resolves to this config's own directory names the
# side: agent = "." makes this the agent repo.

[repos]
work = ".."
agent = "."
"#
        .to_string(),
        ConfigRole::WorkOnly => r#"# vc-config: Vibe Coding workspace configuration
#
# [repos] is the workspace's repo registry: work is this repo's
# path relative to this file's directory. Used to resolve changeID
# paths in git trailers (e.g. ochid: /changeID).

[repos]
work = "."
"#
        .to_string(),
    }
}

/// Renders a commented block documenting every settable workspace
/// config key not already covered by the active `[repos]` block
/// above, sourced from `config_schema::schema()` (itself generated
/// from the `vc-config.md` prototype) so this list cannot drift
/// from the schema.
///
/// Grouped by TOML section (schema/first-seen order), each key
/// emitted via `config_schema::render_key_block`: a multi-line
/// doc-block whose assignment line is `# <leaf> = <value>` (a
/// non-`required` key always renders commented, and every optional
/// key here is non-`required` by construction, see the
/// `workspace.*` skip below), so the whole block parses as
/// comments only.
fn render_optional_keys_block() -> String {
    use crate::config_schema::{Home, render_key_block, schema, section_and_leaf};

    let mut out = String::new();
    out.push_str(
        "\n# Optional keys: uncomment and edit to override the built-in\n\
         # default. `vc-x1 config` prints this list from the binary.\n",
    );

    let mut current_section: Option<String> = None;
    for key in schema() {
        // `[repos]` and `[remote]` are rendered actively above, so
        // their keys are not offered again as commented overrides.
        if key.path.starts_with("repos.") || key.path.starts_with("remote.") {
            continue;
        }
        if !key
            .homes
            .iter()
            .any(|h| matches!(h, Home::WorkspaceCode | Home::WorkspaceBot))
        {
            continue;
        }
        // A key with no default has nothing to offer a generated
        // file: its value is the workspace's to invent. Skipped
        // before its section header is written, or a section whose
        // keys are all defaultless (`[family]`, `[validate]`) would
        // leave a bare header behind with nothing under it.
        if key.default.is_none() {
            continue;
        }
        let (section, _leaf) = section_and_leaf(key.path);
        if current_section.as_deref() != Some(section) {
            // The first section needs a blank line separating it from
            // the intro comment above, while later sections inherit
            // one from the previous key block's trailing blank line
            // (`render_key_block` always ends with one).
            if current_section.is_none() {
                out.push('\n');
            }
            out.push_str(&format!("[{section}]\n"));
            current_section = Some(section.to_string());
        }
        out.push_str(&render_key_block(key));
    }

    out
}

/// The prose a generated `.vc-config.md` opens with, above its
/// one `toml` fence.
///
/// A new workspace's file says what it is and where its
/// documentation lives, and the links are relative to nothing in
/// the new repo, so they name the vc-x1 documentation by url.
const CONFIG_MD_INTRO: &str = "\
# vc-x1 config file

This workspace's configuration. The `toml` fence below is the configuration itself, and the prose
around it is yours to write: only a fence tagged exactly `toml` is read.

Every settable key is documented in vc-x1's `vc-config.md`, and `vc-config-model.md` beside it
shows every table with its default or a typical value. `vc-x1 config` prints the same schema from
the binary you are running.

";

/// Renders the complete generated `.vc-config.md` content for
/// `role`: the intro prose, then one `toml` fence holding the
/// active header + `[repos]` registry and a commented block
/// documenting the rest of the settable-key surface (see
/// `render_optional_keys_block`).
///
/// One fence rather than one per table: everything after `[repos]`
/// is commented, so splitting it into per-table fences would make a
/// document of empty fences. A workspace that uncomments a key is
/// free to split the file up, which the carrier reads the same way.
pub(crate) fn render_vc_config(role: ConfigRole) -> String {
    let mut toml = render_workspace_header(role);
    toml.push_str(&render_optional_keys_block());
    format!("{CONFIG_MD_INTRO}```toml\n{toml}```\n")
}

/// Claude Code's local project settings file, as a work repo's
/// `.gitignore` names it. It holds one user's choices for the
/// project, the sandbox's on or off among them, so it is never
/// committed, while the rest of `.claude/` stays visible to `jj st`.
const CLAUDE_SETTINGS_LOCAL: &str = "/.claude/settings.local.json";

/// Gitignore for a dual workspace's work repo: the agent repo's
/// directory is ignored, since it is a repo of its own.
pub(crate) fn render_work_gitignore(agent_dir: &str) -> String {
    format!("/target\n/{agent_dir}\n/.git\n/.jj\n{CLAUDE_SETTINGS_LOCAL}\n")
}

/// Gitignore for a dual workspace's agent repo. Its
/// `/settings.local.json` is Claude Code's local project settings when the
/// agent directory is `.claude`, and names nothing otherwise.
const GITIGNORE_SESSION: &str = ".git
.jj
/settings.local.json
";

/// Gitignore for a single-repo workspace.
///
/// - Same as `render_work_gitignore` minus the agent directory's
///   entry: there's no agent subdir in single-repo mode.
pub(crate) const GITIGNORE_APP_ONLY: &str = "/target
/.git
/.jj
/.claude/settings.local.json
";

/// Write the POR (single-repo) canned `.vc-config.md` into `dir`.
///
/// Split from the legacy `write_por_config` so the config write is
/// gateable by `--config` while the `.gitignore` write stays
/// unconditional.
fn write_por_vc_config(dir: &Path) -> Result<(), Box<dyn std::error::Error>> {
    write_file(
        &dir.join(crate::config_md::VC_CONFIG_MD),
        &render_vc_config(ConfigRole::WorkOnly),
    )
}

/// Write the POR (single-repo) `.gitignore` into `dir`. Always
/// unconditional: `--config` controls only the config file.
fn write_por_gitignore(dir: &Path) -> Result<(), Box<dyn std::error::Error>> {
    write_file(&dir.join(".gitignore"), GITIGNORE_APP_ONLY)
}

/// Copy a user-supplied config file from `src` to `dir`.
///
/// The destination name follows the source's carrier, `.md` to
/// `.vc-config.md` and anything else to `.vc-config.toml`, since
/// naming a TOML file `.md` would hand the markdown filter a file
/// with no fences and yield an empty config.
///
/// Bytewise copy: no parse, no schema validation. If the content is
/// malformed the project will surface the problem on first
/// `find_workspace_root` / config-reader call. Caller is
/// responsible for path-existence preflight.
fn copy_user_config(src: &Path, dir: &Path) -> Result<(), Box<dyn std::error::Error>> {
    let name = match src.extension().and_then(|e| e.to_str()) {
        Some("md") => crate::config_md::VC_CONFIG_MD,
        _ => crate::desc_helpers::VC_CONFIG_FILE,
    };
    std::fs::copy(src, dir.join(name))
        .map_err(|e| format!("--config: failed to copy {}: {e}", src.display()))?;
    Ok(())
}

/// Write the cycle-record's files, `TODO.md` and `zTOC.md`, each its
/// skeleton, the headings `cycle plan` writes a record into, so a new
/// workspace is ready for its first Todo and its first cycle. A file
/// there, an adopted repo's, is kept.
fn write_record_files(dir: &Path) -> Result<(), Box<dyn std::error::Error>> {
    use crate::cycle::record::{LADDER_FILE, LADDER_SKELETON, TODO_SKELETON};
    for (name, text) in [
        (crate::commit::RECORD, TODO_SKELETON),
        (LADDER_FILE, LADDER_SKELETON),
    ] {
        let path = dir.join(name);
        if path.exists() {
            debug!("init: {} is there, and kept", path.display());
        } else {
            write_file(&path, text)?;
        }
    }
    Ok(())
}

/// Write the dual-mode work-side `.vc-config.md` and `.gitignore`
/// into `dir`. Used by `create_dual` for the work repo.
///
/// `agent_dir` is the agent repo's directory, recorded as
/// `repos.agent` and ignored, and `agent_repo` its name on the
/// remote, recorded as `[remote] agent-repo` so clone need not
/// derive it.
fn write_work_config(
    dir: &Path,
    agent_dir: &str,
    agent_repo: &str,
) -> Result<(), Box<dyn std::error::Error>> {
    write_file(
        &dir.join(crate::config_md::VC_CONFIG_MD),
        &render_vc_config(ConfigRole::DualWork {
            agent_dir,
            agent_repo: Some(agent_repo),
        }),
    )?;
    write_work_gitignore(dir, agent_dir)
}

/// Write the work repo's `.gitignore`, or keep the one an adopted
/// directory already has and give it the lines it lacks: the agent
/// directory's and Claude Code's local project settings file's.
///
/// The agent line is what keeps the agent repo, a repo of its own
/// inside the work tree, out of the work repo's commits.
fn write_work_gitignore(dir: &Path, agent_dir: &str) -> Result<(), Box<dyn std::error::Error>> {
    let path = dir.join(".gitignore");
    if !path.exists() {
        return write_file(&path, &render_work_gitignore(agent_dir));
    }
    let lines = [format!("/{agent_dir}"), CLAUDE_SETTINGS_LOCAL.to_string()];
    crate::file_set::add_lines(&path, &lines)?;
    Ok(())
}

/// Write the dual-mode agent-side `.vc-config.md` and
/// `.gitignore` into `dir`. Used by `create_dual` for the agent repo.
fn write_bot_config(dir: &Path) -> Result<(), Box<dyn std::error::Error>> {
    write_file(
        &dir.join(crate::config_md::VC_CONFIG_MD),
        &render_vc_config(ConfigRole::DualBot),
    )?;
    write_file(&dir.join(".gitignore"), GITIGNORE_SESSION)?;
    Ok(())
}

/// Expand `~` and `$VAR` / `${VAR}` substitutions in a user string.
///
/// - `~` and `~/...` resolve via `HOME`.
/// - Unset env vars are a fatal error (silent empty substitution
///   would mask typos).
/// - Bare `$` with no identifier after stays literal.
pub(crate) fn expand_vars(s: &str) -> Result<String, Box<dyn std::error::Error>> {
    expand_vars_with_home(s, std::env::var("HOME").ok().as_deref())
}

/// [`expand_vars`] with the home directory passed in, `None` when
/// `HOME` is unset, so a test of `~` need not write the process's
/// `HOME`, which every test running beside it reads.
fn expand_vars_with_home(
    s: &str,
    home: Option<&str>,
) -> Result<String, Box<dyn std::error::Error>> {
    let home_expanded = if s == "~" {
        home.ok_or("HOME is not set; cannot expand '~'")?
            .to_string()
    } else if let Some(rest) = s.strip_prefix("~/") {
        let home = home.ok_or("HOME is not set; cannot expand '~/'")?;
        format!("{home}/{rest}")
    } else {
        s.to_string()
    };

    let mut out = String::with_capacity(home_expanded.len());
    let mut chars = home_expanded.chars().peekable();
    while let Some(c) = chars.next() {
        if c != '$' {
            out.push(c);
            continue;
        }
        let (name, braced) = if chars.peek() == Some(&'{') {
            chars.next(); // OK: peeked '{' above, next() must yield it
            let mut name = String::new();
            let mut closed = false;
            for c2 in chars.by_ref() {
                if c2 == '}' {
                    closed = true;
                    break;
                }
                name.push(c2);
            }
            if !closed {
                return Err(format!("unterminated '${{...}}' in '{s}'").into());
            }
            (name, true)
        } else {
            let mut name = String::new();
            while let Some(&c2) = chars.peek() {
                if c2.is_ascii_alphanumeric() || c2 == '_' {
                    name.push(c2);
                    chars.next();
                } else {
                    break;
                }
            }
            (name, false)
        };
        if name.is_empty() {
            out.push('$');
            if braced {
                out.push_str("{}");
            }
            continue;
        }
        let val =
            std::env::var(&name).map_err(|_| format!("env var '${name}' is not set (in '{s}')"))?;
        out.push_str(&val);
    }
    Ok(out)
}

/// True when `s` looks like a git remote URL rather than a path.
///
/// - Scheme-qualified (`scheme://...`).
/// - scp-like SSH form (`user@host:path`).
/// - Everything else is treated as a path.
pub(crate) fn is_remote_url(s: &str) -> bool {
    if s.contains("://") {
        return true;
    }
    if let Some(at) = s.find('@')
        && let Some(colon) = s.find(':')
        && at < colon
        && !s[..at].contains('/')
    {
        return true;
    }
    false
}

/// True when `s` is a GitHub URL (host-based detection).
///
/// - SSH scp-like (`git@github.com:...`).
/// - `ssh://git@github.com/...`.
/// - `https://github.com/...` and `http://github.com/...`.
/// - GitHub URLs route to the `gh repo create` provisioner.
pub(crate) fn is_github_url(s: &str) -> bool {
    s.starts_with("git@github.com:")
        || s.starts_with("ssh://git@github.com/")
        || s.starts_with("https://github.com/")
        || s.starts_with("http://github.com/")
}

/// Normalize a `--repo local=<parent>` value: expand variables,
/// make absolute. Parent doesn't need to exist yet, init creates
/// it.
pub(crate) fn normalize_local_parent(s: &str) -> Result<PathBuf, Box<dyn std::error::Error>> {
    let s = s.trim();
    if s.is_empty() {
        return Err("--repo local: parent dir is empty".into());
    }
    let expanded = expand_vars(s)?;
    let p = PathBuf::from(&expanded);
    let abs = if p.is_absolute() {
        p
    } else {
        std::env::current_dir()?.join(p)
    };
    Ok(crate::common::normalize_path(&abs))
}

/// Append `.git` to a URL-or-path stem if not already present.
///
/// - Lets `--repo-remote git@github.com:u/tf1` normalize to the
///   same URL the default-mode derivation produces.
pub(crate) fn ensure_git_suffix(s: &str) -> String {
    if s.ends_with(".git") {
        s.to_string()
    } else {
        format!("{s}.git")
    }
}

/// How init should provision the remote repositories it pushes to.
/// See `notes/chores/chores-06.md > Generalize --scope across commands
/// (0.40.0) > 0.40.0-1` for the dispatch rules.
#[derive(Debug, PartialEq, Eq)]
pub(crate) enum Provisioner {
    /// `git init --bare` on local paths under `--repo-local`.
    LocalBareInit,
    /// `gh repo create` for GitHub URLs (default mode or
    /// `--repo-remote <github-url>`).
    GhCreate,
    /// Skip any create step: the caller pre-created the remote
    /// (non-GitHub URLs under `--repo-remote`).
    ExternalPreExisting,
}

/// Fully-resolved inputs to the init execution phase.
///
/// - Dispatch and ambiguity rules live in `plan_init`.
/// - Downstream code operates on an `InitPlan`, execution stays
///   linear.
#[derive(Debug)]
pub(crate) struct InitPlan {
    /// Which side(s) this plan creates. `scope.is_work_only()` means
    /// single-repo, `scope.is_both()` means dual.
    pub scope: Scope,
    pub project_dir: PathBuf,
    pub name: String,
    pub work_url: String,
    pub provisioner: Provisioner,
    /// Set only when `provisioner == LocalBareInit`.
    pub work_bare_path: Option<PathBuf>,
    /// GitHub `owner/name` for the work side, only populated for
    /// the `GhCreate` path (`gh repo create` needs it).
    pub gh_work_slug: Option<String>,
    /// The agent side, `Some` exactly when `scope.is_both()`, so a
    /// dual step takes it whole rather than unwrapping its parts.
    pub agent: Option<AgentPlan>,
    /// What the work side starts from, set once the target is read.
    pub work_start: WorkStart,
    /// The `--repo` chain's error, held under `--adopt` until the
    /// target shows whether an origin makes the chain unneeded.
    pub remote_error: Option<String>,
    /// Under `--local-remotes`, the URL of the adopted repo's `origin`,
    /// which the local remotes replace: removed, or kept by `--upstream`.
    pub replaced_origin: Option<String>,
    /// The target is a plain directory holding a `.claude/`, a Claude
    /// Code session's, set once the target is read: the work repo's
    /// `.gitignore` then ignores `/.claude`, so the session's files
    /// are not in the first commit.
    pub session_dir: bool,
    /// The target is adopted: by `--adopt`, or a directory holding
    /// `.claude/` alone, which is taken as empty. Set once the target
    /// is read.
    pub adopting: bool,
}

/// What the work side of a plan starts from.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum WorkStart {
    /// No repo yet: init creates one, in a new directory or around an
    /// adopted plain directory's content, and publishes it.
    Fresh,
    /// A repo `--adopt` grows, whose history stays: init adds one
    /// commit on top. `has_origin` is whether it already has a remote,
    /// in which case the work side creates and pushes nothing, and
    /// `has_config` whether it is a single-repo workspace, whose config
    /// is edited in place rather than written.
    Repo { has_origin: bool, has_config: bool },
}

impl WorkStart {
    /// An adopted repo whose origin makes the work side publish
    /// nothing.
    pub(crate) fn keeps_its_origin(self) -> bool {
        matches!(
            self,
            WorkStart::Repo {
                has_origin: true,
                ..
            }
        )
    }
}

/// The title of the commit adopt adds on top of an existing repo.
pub(crate) const ADOPT_TITLE: &str = "Adopt as a dual-repo workspace";

/// A dual plan's agent side, filled by [`plan_agent_side`].
#[derive(Debug)]
pub(crate) struct AgentPlan {
    /// The directory as the work config records it, one name
    /// (`.agent-session`).
    pub dir: String,
    /// `project_dir` joined with `dir`.
    pub path: PathBuf,
    /// The origin URL.
    pub url: String,
    /// The bare-repo path, `Some` only under `LocalBareInit`.
    pub bare_path: Option<PathBuf>,
    /// The GitHub slug, `Some` only under `GhCreate`.
    pub gh_slug: Option<String>,
}

/// Build an `InitPlan` from CLI args + user config.
///
/// Dispatches on the parsed `<TARGET>` form:
///
/// - `Url(u)` / `OwnerName(o, n)` -> URL is explicit, config not
///   consulted, and `--account` and `--repo` are rejected as
///   meaningless.
/// - `Path(p)` -> `p` is the destination, basename names the repo,
///   remote URL resolved from config via the `--repo` chain.
/// - `BareName(n)` -> destination at `cwd/<n>`, remote resolved
///   from config.
///
/// The `cfg` parameter is the loaded user config: `init` loads it
/// once at entry and passes it through so tests can supply a
/// synthetic config without touching disk.
pub(crate) fn plan_init(
    params: &InitParams,
    cfg: &UserConfig,
) -> Result<InitPlan, Box<dyn std::error::Error>> {
    debug!(
        "init args: target={:?}, name={:?}, account={:?}, repo={:?}, por={}, private={}",
        params.target, params.name, params.account, params.repo, params.por, params.private
    );

    let scope = if params.por {
        Scope(vec![Side::Work])
    } else {
        Scope(vec![Side::Work, Side::Bot])
    };

    if params.config.is_some() && !params.por {
        return Err(
            "--config is only valid with -s por (dual configs are per-side and unconditional)"
                .into(),
        );
    }
    if let Some(ConfigKind::Path(p)) = &params.config
        && !p.exists()
    {
        return Err(format!("--config: path does not exist: {}", p.display()).into());
    }

    if scope.is_work_only() {
        for (set, flag) in [
            (params.adopt, "--adopt"),
            (params.agent_dir.is_some(), "--agent-dir"),
            (params.agent_repo.is_some(), "--agent-repo"),
            (params.agent_suffix.is_some(), "--agent-suffix"),
        ] {
            if set {
                return Err(
                    format!("{flag} is meaningless with -s por (there is no agent repo)").into(),
                );
            }
        }
    }

    let parsed = parse_target(&params.target)?;
    debug!("parse_target: {:?} -> {:?}", params.target, parsed);
    let mut plan = match parsed {
        Target::Url(url) => plan_from_url(params, scope, url),
        Target::Path(p) => plan_from_path(params, scope, p, cfg),
        Target::BareName(n) => plan_from_bare_name(params, scope, n, cfg),
    }?;
    // A held `--repo` error leaves no work URL to derive from yet: the
    // adopted repo's origin supplies one, or the error is raised.
    if plan.scope.is_both() && plan.remote_error.is_none() {
        plan.agent = Some(plan_agent_side(&plan, params)?);
    }
    debug!(
        "plan_init: project_dir={}, name={}, work_url={}, provisioner={:?}, \
         gh_work_slug={:?}, work_bare_path={:?}, agent={:?}",
        plan.project_dir.display(),
        plan.name,
        plan.work_url,
        plan.provisioner,
        plan.gh_work_slug,
        plan.work_bare_path,
        plan.agent,
    );
    Ok(plan)
}

/// Plan when TARGET is a URL or `owner/name` shorthand.
///
/// - URL is explicit, config not consulted.
/// - `--account` / `--repo` are rejected (would have no effect).
/// - `[NAME]` overrides the URL-derived directory name.
fn plan_from_url(
    params: &InitParams,
    scope: Scope,
    url: String,
) -> Result<InitPlan, Box<dyn std::error::Error>> {
    if params.account.is_some() {
        return Err(
            "--account is meaningless with a URL or owner/name TARGET (config not consulted)"
                .into(),
        );
    }
    if params.repo.is_some() {
        return Err(
            "--repo is meaningless with a URL or owner/name TARGET (config not consulted)".into(),
        );
    }
    let work_url = ensure_git_suffix(&url);
    let derived_name = derive_name(&work_url)?;
    let name = params.name.clone().unwrap_or(derived_name);
    let cwd = std::env::current_dir()?;
    let project_dir = cwd.join(&name);

    let provisioner = if is_github_url(&work_url) {
        Provisioner::GhCreate
    } else {
        Provisioner::ExternalPreExisting
    };
    let gh_work_slug = if provisioner == Provisioner::GhCreate {
        Some(github_slug_from_url(&work_url)?)
    } else {
        None
    };

    build_plan(
        scope,
        name,
        project_dir,
        work_url,
        provisioner,
        gh_work_slug,
    )
}

/// Plan when TARGET is a path. Path IS the destination and
/// basename names the repo. Remote resolved via the `--repo` chain.
fn plan_from_path(
    params: &InitParams,
    scope: Scope,
    path: PathBuf,
    cfg: &UserConfig,
) -> Result<InitPlan, Box<dyn std::error::Error>> {
    if params.name.is_some() {
        return Err(
            "[NAME] is meaningless with a path TARGET (path already names the destination)".into(),
        );
    }
    let project_dir = resolve_path_target(&path)?;
    let last = project_dir
        .file_name()
        .ok_or_else(|| {
            format!(
                "path TARGET '{}' has no last component, so no repo name can be derived",
                path.display()
            )
        })?
        .to_str()
        .ok_or("path TARGET is not valid UTF-8")?;
    // Through `derive_name`, the same normalization a URL target
    // gets, so a `foo.git` directory yields the repo name `foo`
    // rather than `foo.git`. The two branches answering this
    // differently is what made a `./tmp/xx1.git` target ask GitHub
    // for `xx1.git`, get `xx1` (GitHub drops the suffix), and then
    // write a remote pointing at the name it never created
    // (2026-08-28, bugs.md).
    let name = derive_name(last)?;
    plan_from_chain(params, scope, name, project_dir, cfg)
}

/// Plan when TARGET is a bare alphanumeric NAME. Destination at
/// `cwd/<NAME>`, remote resolved via the `--repo` chain.
fn plan_from_bare_name(
    params: &InitParams,
    scope: Scope,
    name: String,
    cfg: &UserConfig,
) -> Result<InitPlan, Box<dyn std::error::Error>> {
    if params.name.is_some() {
        return Err(
            "[NAME] is meaningless with a bare-NAME TARGET (TARGET already names the repo)".into(),
        );
    }
    let cwd = std::env::current_dir()?;
    let project_dir = cwd.join(&name);
    plan_from_chain(params, scope, name, project_dir, cfg)
}

/// Resolve the `--repo` chain and plan from it.
///
/// Under `--adopt`, a failed resolution is held rather than raised:
/// an adopted repo with an origin takes its remotes from that, and
/// needs no chain, so the error is raised only once the target turns
/// out to have none ([`plan_existing_repo`]). The plan it leaves is a
/// placeholder, which the origin replaces.
fn plan_from_chain(
    params: &InitParams,
    scope: Scope,
    name: String,
    project_dir: PathBuf,
    cfg: &UserConfig,
) -> Result<InitPlan, Box<dyn std::error::Error>> {
    if let Some(given) = &params.local_remotes {
        let remotes = local_remotes_dir(given.as_deref(), cfg)?;
        return plan_local(scope, name, project_dir, &remotes, BareNames::ByRepo);
    }
    match config::resolve_repo(cfg, params.account.as_deref(), params.repo.as_ref()) {
        Ok((cat, val)) => plan_from_resolved(scope, name, project_dir, &cat, &val),
        Err(e) if params.adopt => {
            let mut plan = build_plan(
                scope,
                name,
                project_dir,
                String::new(),
                Provisioner::ExternalPreExisting,
                None,
            )?;
            plan.remote_error = Some(e.to_string());
            Ok(plan)
        }
        Err(e) => Err(e),
    }
}

/// The directory `--local-remotes` puts the bare remotes in: the one
/// `given` with it, else the user config's `[default] local-remotes`,
/// and refused when neither names one, saying both, since a default
/// made up here would write into a home unasked.
fn local_remotes_dir(
    given: Option<&str>,
    cfg: &UserConfig,
) -> Result<String, Box<dyn std::error::Error>> {
    if let Some(dir) = given.or(cfg.default_local_remotes.as_deref()) {
        return Ok(dir.to_string());
    }
    let path = config::config_path()
        .map(|p| p.display().to_string())
        .unwrap_or_else(|_| "~/.config/vc-x1/config.toml".to_string()); // OK: the path is only shown
    Err(format!(
        "--local-remotes names no directory\n  give one, `--local-remotes <DIR>`,\n  or set \
         the default in {path}:\n\n  [default]\n  local-remotes = \"~/local-remotes\""
    )
    .into())
}

/// Build an `InitPlan` for a Path or BareName target after the
/// `--repo` chain has resolved to `(category, value)`. Dispatches
/// to `plan_remote` (URL prefix) or `plan_local` (fixture parent).
fn plan_from_resolved(
    scope: Scope,
    name: String,
    project_dir: PathBuf,
    category: &str,
    value: &str,
) -> Result<InitPlan, Box<dyn std::error::Error>> {
    match category {
        "remote" => plan_remote(scope, name, project_dir, value),
        "local" => plan_local(scope, name, project_dir, value, BareNames::Fixed),
        other => Err(format!(
            "--repo category '{other}' is not recognized: built-ins are 'remote' and 'local'"
        )
        .into()),
    }
}

/// Plan for `category = "remote"`: URL prefix + `/<NAME>.git`.
fn plan_remote(
    scope: Scope,
    name: String,
    project_dir: PathBuf,
    url_prefix: &str,
) -> Result<InitPlan, Box<dyn std::error::Error>> {
    let prefix = url_prefix.trim_end_matches('/');
    let work_url = format!("{prefix}/{name}.git");
    let provisioner = if is_github_url(&work_url) {
        Provisioner::GhCreate
    } else {
        Provisioner::ExternalPreExisting
    };
    let gh_work_slug = if provisioner == Provisioner::GhCreate {
        Some(github_slug_from_url(&work_url)?)
    } else {
        None
    };
    build_plan(
        scope,
        name,
        project_dir,
        work_url,
        provisioner,
        gh_work_slug,
    )
}

/// How [`plan_local`] names the bare repos under its parent.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum BareNames {
    /// `--repo local`: one workspace per parent, `remote-work.git` or
    /// `remote.git`, the names the fixtures and `clone` round-trip.
    Fixed,
    /// `--local-remotes`: `<name>.git`, so many workspaces share a parent.
    ByRepo,
}

/// Plan for bare repos under a parent dir, `--repo local`'s and
/// `--local-remotes`'s.
///
/// - Dual: the work bare, `<parent>/remote-work.git` or
///   `<parent>/<name>.git`, and the agent bare beside it, named by
///   [`plan_agent_side`] (`remote-work.agent-session.git` or
///   `<name>.agent-session.git`).
/// - POR: `<parent>/remote.git` or `<parent>/<name>.git`.
///
/// The agent bare's name is recorded in the work config, which is
/// what `clone` reads to locate it, so a locally init'd project
/// round-trips through `vc-x1 clone` (bugs.md #2).
fn plan_local(
    scope: Scope,
    name: String,
    project_dir: PathBuf,
    parent_spec: &str,
    names: BareNames,
) -> Result<InitPlan, Box<dyn std::error::Error>> {
    let parent = normalize_local_parent(parent_spec)?;

    let work_bare = match names {
        BareNames::ByRepo => parent.join(format!("{name}.git")),
        BareNames::Fixed if scope.is_work_only() => parent.join("remote.git"),
        BareNames::Fixed => parent.join("remote-work.git"),
    };
    Ok(InitPlan {
        scope,
        work_url: work_bare.to_string_lossy().to_string(),
        work_bare_path: Some(work_bare),
        project_dir,
        name,
        provisioner: Provisioner::LocalBareInit,
        gh_work_slug: None,
        agent: None,
        work_start: WorkStart::Fresh,
        remote_error: None,
        replaced_origin: None,
        session_dir: false,
        adopting: false,
    })
}

/// Compose an `InitPlan` for the URL-style provisioners (`GhCreate`
/// and `ExternalPreExisting`): both `plan_from_url` and
/// `plan_remote` share this tail because the only difference between
/// them is how they construct the URL.
fn build_plan(
    scope: Scope,
    name: String,
    project_dir: PathBuf,
    work_url: String,
    provisioner: Provisioner,
    gh_work_slug: Option<String>,
) -> Result<InitPlan, Box<dyn std::error::Error>> {
    Ok(InitPlan {
        scope,
        project_dir,
        name,
        work_url,
        provisioner,
        work_bare_path: None,
        gh_work_slug,
        agent: None,
        work_start: WorkStart::Fresh,
        remote_error: None,
        replaced_origin: None,
        session_dir: false,
        adopting: false,
    })
}

/// A dual plan's agent side, from the work side and the `--agent-*`
/// flags, one rule for every provisioner.
///
/// - The directory is `--agent-dir`, else `.agent-session`.
/// - The remote name is `--agent-repo`, else the work URL's last
///   segment plus `--agent-suffix`, else plus `.agent-session`, and
///   the URL is the work URL with that segment replaced, so the two
///   repos are siblings under one owner.
/// - The local bare, under `--repo local`, is that URL as a path,
///   and the GitHub slug, under `gh repo create`, is read off it.
fn plan_agent_side(
    plan: &InitPlan,
    params: &InitParams,
) -> Result<AgentPlan, Box<dyn std::error::Error>> {
    let agent_dir = params
        .agent_dir
        .clone()
        .unwrap_or_else(|| DEFAULT_AGENT_DIR.to_string()); // OK: absent flag means the default
    let suffix = params
        .agent_suffix
        .as_deref()
        .unwrap_or(DEFAULT_AGENT_SUFFIX); // OK: absent flag means the default
    let remote_name = match &params.agent_repo {
        Some(name) => name.clone(),
        None => format!("{}{suffix}", derive_name(&plan.work_url)?),
    };
    let url = crate::url::agent_url(&plan.work_url, &remote_name);
    Ok(AgentPlan {
        path: plan.project_dir.join(&agent_dir),
        dir: agent_dir,
        bare_path: match plan.provisioner {
            Provisioner::LocalBareInit => Some(PathBuf::from(&url)),
            _ => None,
        },
        gh_slug: match plan.provisioner {
            Provisioner::GhCreate => Some(github_slug_from_url(&url)?),
            _ => None,
        },
        url,
    })
}

/// Resolve a Path target to an absolute `PathBuf`. Handles `~`,
/// `~/X`, `$VAR`, `${VAR}` expansion, makes relative paths
/// absolute against cwd, and lexically normalizes `.` / `..`. The
/// resulting path is **not** required to exist (init creates it).
fn resolve_path_target(p: &Path) -> Result<PathBuf, Box<dyn std::error::Error>> {
    let s = p.to_str().ok_or("path TARGET is not valid UTF-8")?;
    let expanded = expand_vars(s)?;
    let pb = PathBuf::from(&expanded);
    let abs = if pb.is_absolute() {
        pb
    } else {
        std::env::current_dir()?.join(pb)
    };
    Ok(crate::common::normalize_path(&abs))
}

/// Extract the `owner/name` slug from a GitHub URL (any of the
/// supported forms: SSH scp-like, `ssh://`, `https://`).
pub(crate) fn github_slug_from_url(url: &str) -> Result<String, Box<dyn std::error::Error>> {
    let stem = url.strip_suffix(".git").unwrap_or(url);
    // The slug is the last two path components, `owner/name`.
    if let Some(path) = stem
        .strip_prefix("git@github.com:")
        .or_else(|| stem.strip_prefix("ssh://git@github.com/"))
        .or_else(|| stem.strip_prefix("https://github.com/"))
        .or_else(|| stem.strip_prefix("http://github.com/"))
    {
        let parts: Vec<&str> = path.split('/').collect();
        if parts.len() >= 2 {
            let name = parts[parts.len() - 1];
            // GitHub drops a trailing `.git` from a repo name at
            // creation, so asking for one means the repo it makes
            // is not the repo the remote we then write points at,
            // and the first push fails with "the repository
            // exists" being the false half (2026-08-28, bugs.md).
            // Refused here rather than repaired, since silently
            // renaming what the caller asked for is how the
            // mismatch started.
            if name.ends_with(".git") {
                return Err(format!(
                    "repo name '{name}' ends with '.git', which GitHub drops at creation, so \
                     the repo would be '{}'. Name it '{}' instead",
                    name.trim_end_matches(".git"),
                    name.trim_end_matches(".git")
                )
                .into());
            }
            return Ok(format!("{}/{name}", parts[parts.len() - 2]));
        }
    }
    Err(format!("cannot extract owner/name slug from GitHub URL '{url}'").into())
}

impl InitArgs {
    /// Refuse what `--local-remotes` cannot mean: a URL, as its value or
    /// the target's, since nothing leaves the machine, and the flags
    /// that name another remote, an existing directory, or a publish.
    fn check_local_remotes(&self) -> Result<(), String> {
        let Some(dir) = &self.local_remotes else {
            return Ok(());
        };
        for (set, flag) in [
            (self.name.is_some(), "--name"),
            (self.account.value.is_some(), "--account"),
            (self.repo.value.is_some(), "--repo"),
            (self.provision.private.value, "--private"),
        ] {
            if set {
                return Err(format!(
                    "{flag} is not taken with --local-remotes: its remotes are in DIR, and \
                     nothing leaves this machine"
                ));
            }
        }
        // Only a URL is refused: `tmp/remotes`, ambiguous as a target, is
        // a path here, since a test repo's remotes are never on GitHub.
        if let Some(path) = dir
            && let Ok(Target::Url(_)) = parse_target(path)
        {
            return Err(format!(
                "--local-remotes takes a path, and '{path}' is a URL: nothing leaves this machine"
            ));
        }
        if let Some(target) = &self.target
            && let Ok(Target::Url(_)) = parse_target(target)
        {
            return Err(format!(
                "the target '{target}' is a URL, and --local-remotes makes a workspace at a path: nothing leaves this \
                 machine"
            ));
        }
        Ok(())
    }
}

impl SubcommandRunner for InitArgs {
    type Params = InitParams;

    /// Refuse the retired positionals and `--por`, else delegate to
    /// the `From<&InitArgs>` impl in [`crate::init::params`].
    fn to_params(&self) -> Result<Self::Params, String> {
        if let Some(t) = &self.target_flag {
            return Err(format!(
                "init --target: the target is positional now: `vc-x1 init {t}`"
            ));
        }
        if let Some(name) = self.retired.first() {
            return Err(format!(
                "init: the one positional is the TARGET, and '{name}' is a second: the directory \
                 name is `--name {name}`"
            ));
        }
        self.por.check("init")?;
        self.check_local_remotes()?;
        Ok(InitParams::from(self))
    }

    /// Run the existing `init` op.
    fn run(ctx: &mut Context, params: &Self::Params) -> Result<(), Box<dyn std::error::Error>> {
        init(ctx, params)
    }
}

/// Init entry point: runs the dual or POR provisioning flow.
///
/// Takes the shared `Context` (loaded user config) and the flat
/// `InitParams`. CLI builds both at the binary edge in main.rs,
/// and tests construct `InitParams` directly.
///
/// `params.create_symlink` controls the `~/.claude/projects/`
/// symlink side effect:
///
/// - `true`: CLI behavior, where step 11 creates the symlink for
///   dual-scope runs.
/// - `false`: suppresses that side effect, used by test
///   harnesses (`test_helpers::Fixture`, `test_helpers::FixturePor`)
///   so parallel fixtures don't collide on the user's home dir.
pub fn init(ctx: &Context, params: &InitParams) -> Result<(), Box<dyn std::error::Error>> {
    debug!("init: enter");

    let create_symlink = params.create_symlink;
    let cfg = &ctx.user_config;
    let mut plan = plan_init(params, cfg)?;
    let state = adopt::detect_target_state(&plan.project_dir)?;
    debug!("init: target is {state:?}");

    // --- Preflight ---
    info!("Preflight checks...");

    // A directory holding `.claude/` alone is what a Claude Code
    // session started there leaves, so it is taken as an empty one. A
    // plain repo takes no `--adopt`, and so not this either.
    plan.session_dir =
        state == adopt::TargetState::PlainDir && adopt::holds_claude(&plan.project_dir);
    plan.adopting = params.adopt
        || (plan.session_dir
            && plan.agent.is_some()
            && adopt::holds_only_claude(&plan.project_dir));
    check_target_state(&plan.project_dir, &state, plan.adopting)?;
    let set = set::SetPlan::new(&params.set, &plan.project_dir)?;
    let adopting_repo = matches!(
        state,
        adopt::TargetState::Por | adopt::TargetState::SingleRepo
    );
    let git_only = adopting_repo && adopt::is_git_only(&plan.project_dir);
    if adopting_repo {
        adopt::check_colocation(&plan.project_dir)?;
        // A git-only repo's working copy is read once jj colocates it.
        if !git_only {
            adopt::check_clean(&plan.project_dir)?;
        }
        plan_existing_repo(&mut plan, params, state == adopt::TargetState::SingleRepo)?;
    }
    if let Some(e) = &plan.remote_error {
        return Err(format!("{e} (the target has no origin to take the remotes from)").into());
    }

    // No "is jj installed" probe: init runs through
    // jj-lib, and main's version gate already errored out on a
    // missing or mismatched jj CLI before dispatch.
    if plan.provisioner == Provisioner::GhCreate {
        debug!("verify gh CLI is installed + authenticated");
        gh(&["auth", "status"], Path::new("."))
            .map_err(|_| "gh is not installed or not authenticated (run: gh auth login)")?;
    }
    // The symlink is the last step, after the push, so a path it
    // cannot take is refused here, with nothing made.
    if plan.agent.is_some() && create_symlink {
        symlink::check(&plan.project_dir)?;
    }
    if let Some(agent) = &plan.agent
        && agent.path.exists()
    {
        return Err(format!(
            "'{}' already exists: name another agent directory with --agent-dir",
            agent.path.display()
        )
        .into());
    }

    match &plan.provisioner {
        Provisioner::GhCreate => {
            // An adopted repo's own origin has no slug to check: it
            // exists already, and nothing creates it.
            if let Some(work_slug) = plan.gh_work_slug.as_ref() {
                let (work_owner, work_name) = split_slug(work_slug)?;
                if gh_repo_exists(work_owner, work_name)? {
                    return Err(format!("GitHub repo '{work_slug}' already exists").into());
                }
            }
            if let Some(bot_slug) = plan.agent.as_ref().and_then(|a| a.gh_slug.as_ref()) {
                let (bot_owner, bot_name) = split_slug(bot_slug)?;
                if gh_repo_exists(bot_owner, bot_name)? {
                    return Err(format!("GitHub repo '{bot_slug}' already exists").into());
                }
            }
        }
        Provisioner::LocalBareInit => {
            if let Some(work_bare) = plan.work_bare_path.as_ref()
                && work_bare.exists()
            {
                return Err(format!(
                    "bare repo '{}' already exists; refusing to clobber",
                    work_bare.display()
                )
                .into());
            }
            if let Some(bot_bare) = plan.agent.as_ref().and_then(|a| a.bare_path.as_ref())
                && bot_bare.exists()
            {
                return Err(format!(
                    "bare repo '{}' already exists; refusing to clobber",
                    bot_bare.display()
                )
                .into());
            }
        }
        Provisioner::ExternalPreExisting => {
            // For path-shaped URLs: the path must exist (caller
            // pre-created with `git init --bare`). For scheme-URL
            // values we can't preflight cheaply, let git push
            // surface failures.
            if !is_remote_url(&plan.work_url) {
                let p = PathBuf::from(&plan.work_url);
                if !p.exists() {
                    return Err(format!(
                        "--repo-remote: work path '{}' does not exist, \
                         pre-create with `git init --bare`, or use --repo-local for \
                         fixture creation",
                        p.display()
                    )
                    .into());
                }
            }
            if let Some(bot_url) = plan.agent.as_ref().map(|a| &a.url)
                && !is_remote_url(bot_url)
            {
                let p = PathBuf::from(bot_url);
                if !p.exists() {
                    return Err(format!(
                        "--repo-remote: bot path '{}' does not exist, \
                         pre-create with `git init --bare`, or use --repo-local for \
                         fixture creation",
                        p.display()
                    )
                    .into());
                }
            }
        }
    }

    let visibility = if params.private {
        "--private"
    } else {
        "--public"
    };

    let steps = steps::Steps::new(&plan, params, set.as_ref(), visibility, create_symlink);
    if params.dry_run {
        if plan.adopting {
            info!(
                "Dry run, adopting {}, {}, would execute:",
                plan.project_dir.display(),
                state.describe()
            );
        } else {
            info!("Dry run, would execute:");
        }
        steps.print_all();
        if let Some(set) = &set {
            info!("The file set's files, a starter written only where absent:");
            for line in set.files()? {
                info!("  {line}");
            }
            if !set.gitignore().is_empty() {
                info!("The lines it adds to .gitignore where lacking:");
                for line in set.gitignore() {
                    info!("  {line}");
                }
            }
        }
        return Ok(());
    }

    if git_only {
        steps.begin(steps::Step::Colocate);
        adopt::colocate(&plan.project_dir)?;
    }
    if let Err(e) = check_adopted(&plan, git_only) {
        if git_only {
            undo_colocation(&plan.project_dir);
        }
        return Err(e);
    }

    match &plan.agent {
        None => create_por(params, &plan, set.as_ref(), &steps, visibility),
        Some(agent) => create_dual(params, &plan, agent, set.as_ref(), &steps, visibility),
    }
}

/// The checks an adopted repo takes once jj can read it, before
/// anything is written: a git-only repo's clean working copy, and an
/// agent remote init does not create, which must exist.
///
/// The remote is asked for its heads, so one that does not exist, or
/// cannot be reached, is refused here and not at the push, after the
/// work repo was committed and the agent repo made.
fn check_adopted(plan: &InitPlan, git_only: bool) -> Result<(), Box<dyn std::error::Error>> {
    if !matches!(plan.work_start, WorkStart::Repo { .. }) {
        return Ok(());
    }
    if git_only {
        adopt::check_clean(&plan.project_dir)?;
    }
    if plan.provisioner == Provisioner::ExternalPreExisting
        && let Some(agent) = &plan.agent
        && is_remote_url(&agent.url)
        && let Err(e) = jj::git_ls_remote_heads(&plan.project_dir, &agent.url)
    {
        return Err(format!(
            "--adopt: the agent repo's remote {} does not exist or cannot be reached, and init \
             creates a remote only on GitHub or as a path: create it first ({e})",
            agent.url
        )
        .into());
    }
    Ok(())
}

/// Take back the colocation of a git-only repo whose adopt was then
/// refused, so a refusal leaves the repo as it was found. The `.jj`
/// directory is init's own, made moments before.
fn undo_colocation(dir: &Path) {
    if let Err(e) = std::fs::remove_dir_all(dir.join(".jj")) {
        warn!(
            "could not remove {}, made by this run: {e}",
            dir.join(".jj").display()
        );
    }
}

/// Create-from-empty orchestrator for `-s por` (single repo).
///
/// Composes (in order):
/// - `prepare_local_repo` -> conditional `.vc-config.md` write
///   (gated by `--config`) -> `write_por_gitignore` (always) ->
///   `write_record_files` -> `set`'s copy, with `--from` ->
///   `commit_initial` (`OchidStrategy::None`).
/// - `push_repo` for work side (no `clean_exclude`).
/// - No cross-reference (no bot repo), no bot push, no symlink.
///
/// `steps` numbers and titles each step as it starts.
fn create_por(
    params: &InitParams,
    plan: &InitPlan,
    set: Option<&set::SetPlan>,
    steps: &steps::Steps,
    visibility: &str,
) -> Result<(), Box<dyn std::error::Error>> {
    use steps::Step;

    steps.begin(Step::PrepareWork);
    prepare_local_repo(&plan.project_dir, "work")?;
    steps.begin(Step::ConfigWork);
    match &params.config {
        None => write_por_vc_config(&plan.project_dir)?,
        Some(ConfigKind::None) => {} // skip, user asked not to write
        Some(ConfigKind::Path(p)) => copy_user_config(p, &plan.project_dir)?,
    }
    write_por_gitignore(&plan.project_dir)?;
    write_record_files(&plan.project_dir)?;
    if let Some(set) = set {
        steps.begin(Step::CopySet);
        set.copy(&plan.project_dir)?;
    }
    steps.begin(Step::CommitWork);
    let work_chid = commit_initial(
        &plan.project_dir,
        "work",
        INITIAL_TITLE,
        OchidStrategy::None,
    )?;
    // Colocated, so the jj commit id is the git hash.
    let hash = jj::cid_of(&plan.project_dir, "@-")?;
    debug!("work repo: chid={work_chid} hash={hash}");

    steps.begin(Step::PublishWork);
    let work_chid_final = push_repo(
        &plan.project_dir,
        "work",
        plan,
        params,
        visibility,
        &plan.work_url,
        plan.gh_work_slug.as_deref(),
        plan.work_bare_path.as_deref(),
    )?;

    info!("");
    info!("Done! Project created at {}", plan.project_dir.display());
    info!(
        "  Work repo:    {}  (chid={work_chid_final})",
        plan.work_url
    );

    debug!("init: exit");
    Ok(())
}

/// Create-from-empty orchestrator for the default dual shape.
///
/// Composes (in order):
/// - Work side: `prepare_local_repo` -> `write_work_config` ->
///   `write_record_files` -> `set`'s copy, with `--from` ->
///   `commit_initial` (`OchidStrategy::Placeholder`).
/// - Bot side: `prepare_local_repo` -> `write_bot_config`
///   -> `commit_initial` (`OchidStrategy::Placeholder`).
/// - `cross_ref_ochids`: rewrite both initial commits' placeholder
///   trailers once each side's chid is known.
/// - `push_repo` for bot side (no `clean_exclude`).
/// - `push_repo` for work side.
/// - `symlink::install` (when `create_symlink`).
fn create_dual(
    params: &InitParams,
    plan: &InitPlan,
    agent: &AgentPlan,
    set: Option<&set::SetPlan>,
    steps: &steps::Steps,
    visibility: &str,
) -> Result<(), Box<dyn std::error::Error>> {
    use steps::Step;

    // An adopted repo is prepared already, and keeps its history: its
    // commit goes on top of it under a title of its own.
    let work_title = match plan.work_start {
        WorkStart::Fresh => {
            steps.begin(Step::PrepareWork);
            prepare_local_repo(&plan.project_dir, "work")?;
            INITIAL_TITLE
        }
        WorkStart::Repo { .. } => ADOPT_TITLE,
    };
    steps.begin(Step::ConfigWork);
    // The recorded name is the agent-repo's *remote* name, the last
    // segment of its origin URL, which need not follow the project's
    // name: a fixture whose bare is `remote-work.agent-session.git` under
    // a project called `tr` shows the two diverging.
    let agent_repo = derive_name(&agent.url)?;
    if let WorkStart::Repo {
        has_config: true, ..
    } = plan.work_start
    {
        adopt::add_agent_to_config(&plan.project_dir, &agent.dir, &agent_repo)?;
        write_work_gitignore(&plan.project_dir, &agent.dir)?;
    } else {
        write_work_config(&plan.project_dir, &agent.dir, &agent_repo)?;
    }
    if plan.session_dir {
        let line = [format!("/{}", adopt::CLAUDE_DIR)];
        crate::file_set::add_lines(&plan.project_dir.join(".gitignore"), &line)?;
    }
    write_record_files(&plan.project_dir)?;
    if let Some(set) = set {
        steps.begin(Step::CopySet);
        set.copy(&plan.project_dir)?;
    }
    steps.begin(Step::CommitWork);
    let work_chid = commit_initial(
        &plan.project_dir,
        "work",
        work_title,
        OchidStrategy::Placeholder,
    )?;

    steps.begin(Step::PrepareAgent);
    prepare_local_repo(&agent.path, "agent")?;
    steps.begin(Step::ConfigAgent);
    write_bot_config(&agent.path)?;
    steps.begin(Step::CommitAgent);
    let agent_chid = commit_initial(
        &agent.path,
        "agent",
        INITIAL_TITLE,
        OchidStrategy::Placeholder,
    )?;

    steps.begin(Step::CrossLink);
    let trailer_url = |url| (!params.no_url_trailer).then_some(url);
    cross_ref_ochids(
        CrossRefSide {
            dir: &plan.project_dir,
            url: trailer_url(plan.work_url.as_str()),
            chid: &work_chid,
        },
        work_title,
        CrossRefSide {
            dir: &agent.path,
            url: trailer_url(agent.url.as_str()),
            chid: &agent_chid,
        },
    )?;

    steps.begin(Step::PublishAgent);
    let agent_chid_final = push_repo(
        &agent.path,
        "agent",
        plan,
        params,
        visibility,
        &agent.url,
        agent.gh_slug.as_deref(),
        agent.bare_path.as_deref(),
    )?;
    // An adopted repo with an origin publishes nothing: its commit is
    // the user's to land, as any change of theirs is.
    let work_chid_final = if plan.work_start.keeps_its_origin() {
        jj::chid_of(&plan.project_dir, "@-")?
    } else {
        if plan.replaced_origin.is_some() {
            steps.begin(Step::ReplaceOrigin);
            match &params.upstream {
                Some(name) => jj::git_remote_rename(&plan.project_dir, "origin", name)?,
                None => jj::git_remote_remove(&plan.project_dir, "origin")?,
            }
        }
        steps.begin(Step::PublishWork);
        push_repo(
            &plan.project_dir,
            "work",
            plan,
            params,
            visibility,
            &plan.work_url,
            plan.gh_work_slug.as_deref(),
            plan.work_bare_path.as_deref(),
        )?
    };

    let sl_opt = if params.create_symlink {
        steps.begin(Step::Symlink);
        Some(symlink::install(&plan.project_dir)?)
    } else {
        None
    };

    info!("");
    info!("Done! Project created at {}", plan.project_dir.display());
    info!(
        "  Work repo:    {}  (chid={work_chid_final})",
        plan.work_url
    );
    info!("  Agent repo:   {}  (chid={agent_chid_final})", agent.url);
    if let Some(sl) = sl_opt.as_ref() {
        info!(
            "  Symlink:      {} -> {}",
            sl.symlink_path.display(),
            sl.abs_target.display()
        );
    }

    debug!("init: exit");
    Ok(())
}

/// Push primitive: bookmark + provision + publish on `target`.
/// Returns the final chid (`jj @-`).
///
/// jj-only since 0.76.0-5: jj stays colocated throughout, set
/// the bookmark, provision the remote, `jj git remote add`, then
/// `jj git push`, which establishes tracking as a side effect
/// (no `--allow-new`). The former strip-jj -> git-push ->
/// re-colocate dance (`git clean -xdf`, `git checkout`,
/// `git remote add`, `git push -u`, `jj git init --colocate`)
/// was a leftover of the abandoned submodule design, and the symlink
/// design never needed jj evicted.
///
/// - `target`: repo working dir (already populated by
///   `prepare_local_repo` + `commit_initial`).
/// - `info_label`: narration tag (`"work"`, `"agent"`, etc.).
/// - `plan` / `params` / `visibility` / `remote_url` / `gh_slug` /
///   `bare_path`: forwarded to `run_remote_step`.
#[allow(clippy::too_many_arguments)]
fn push_repo(
    target: &Path,
    info_label: &str,
    plan: &InitPlan,
    params: &InitParams,
    visibility: &str,
    remote_url: &str,
    gh_slug: Option<&str>,
    bare_path: Option<&Path>,
) -> Result<String, Box<dyn std::error::Error>> {
    debug!("place {info_label}-side main bookmark at the initial commit");
    jj::bookmark_set(target, "main", "@-")?;

    run_remote_step(
        info_label, plan, remote_url, gh_slug, bare_path, visibility, target, params,
    )?;

    crate::common::verify_tracking(target, "main")?;
    jj::chid_of(target, "@-")
}

/// Provision one side's remote and push its `main` there.
///
/// - Provision the remote per the plan's provisioner.
/// - Add `origin` and push `main` with retry.
/// - Centralizing keeps both sides' step bodies identical.
#[allow(clippy::too_many_arguments)]
fn run_remote_step(
    side_label: &str,
    plan: &InitPlan,
    remote_url: &str,
    gh_slug: Option<&str>,
    bare_path: Option<&Path>,
    visibility: &str,
    push_from: &Path,
    params: &InitParams,
) -> Result<(), Box<dyn std::error::Error>> {
    match &plan.provisioner {
        Provisioner::GhCreate => {
            // Safe: GhCreate always supplies gh_slug.
            #[allow(clippy::unwrap_used)]
            let slug = gh_slug.unwrap(); // OK: GhCreate path always sets gh_slug
            debug!("create GitHub repo {slug} ({side_label})");
            debug!("create {side_label}-side remote on GitHub");
            gh(&["repo", "create", slug, visibility], &plan.project_dir)?;
        }
        Provisioner::LocalBareInit => {
            // Safe: LocalBareInit always supplies bare_path.
            #[allow(clippy::unwrap_used)]
            let bare = bare_path.unwrap(); // OK: LocalBareInit path always sets bare_path
            debug!("init local bare repo at {} ({side_label})", bare.display());
            debug!("init {side_label}-side bare repo as the local origin");
            init_bare_main(bare)?;
        }
        Provisioner::ExternalPreExisting => {
            debug!("use pre-existing {side_label} remote {remote_url}");
        }
    }
    debug!("point {side_label}-side jj at its remote");
    jj::git_remote_add(push_from, "origin", remote_url)?;
    debug!("publish {side_label}-side initial commit; retry for GhCreate's async propagation");
    // The facade's push establishes tracking as a side effect: no
    // `--allow-new`, no follow-up `jj bookmark track`.
    retry_op(&params.push_retry, || {
        jj::git_push_bookmark(push_from, "main", jj::Force::Refuse)
    })?;
    Ok(())
}

/// Create a bare git repo at `path` with `main` as the initial
/// branch, via gix (was a `git init --bare
/// --initial-branch=main` spawn, the last `git` spawn in init).
///
/// The branch is pinned by an in-memory `init.defaultBranch`
/// override, matching the spawned form's `--initial-branch=main`:
/// the user's own git config must not steer which branch vc-x1
/// publishes to.
fn init_bare_main(path: &Path) -> Result<(), Box<dyn std::error::Error>> {
    use gix::sec::trust::DefaultForLevel;
    // A `--repo local` parent need not exist or hold the workspace, and
    // gix makes only the last directory.
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    let open_opts = gix::open::Options::default_for_level(gix::sec::Trust::Full)
        .config_overrides(["init.defaultBranch=main"]);
    gix::ThreadSafeRepository::init_opts(
        path,
        gix::create::Kind::Bare,
        gix::create::Options::default(),
        open_opts,
    )?;
    Ok(())
}

/// Point a plan at a repo `--adopt` grows.
///
/// With an `origin`, that remote is the work repo's, and the agent's
/// is derived beside it: the provisioner is read off the origin, a
/// GitHub URL meaning `gh repo create`, a path a bare repo beside it,
/// anything else an agent remote that must exist already. `--repo`
/// and `--account` are refused then, since the origin names the
/// remotes. With no origin, the plan `--repo` resolved stands, and the
/// work side is created and pushed as a fresh one would be.
fn plan_existing_repo(
    plan: &mut InitPlan,
    params: &InitParams,
    has_config: bool,
) -> Result<(), Box<dyn std::error::Error>> {
    let origin = jj::remote_url(&plan.project_dir, "origin")?;
    if params.local_remotes.is_some() {
        return plan_test_adopt(plan, params, origin, has_config);
    }
    let Some(origin) = origin else {
        plan.work_start = WorkStart::Repo {
            has_origin: false,
            has_config,
        };
        return Ok(());
    };
    for (set, flag) in [
        (params.repo.is_some(), "--repo"),
        (params.account.is_some(), "--account"),
    ] {
        if set {
            return Err(format!(
                "{flag} is meaningless when the adopted repo has an origin ({origin}): the \
                 agent repo's remote is derived beside it"
            )
            .into());
        }
    }
    plan.provisioner = if is_github_url(&origin) {
        Provisioner::GhCreate
    } else if !is_remote_url(&origin) {
        Provisioner::LocalBareInit
    } else {
        Provisioner::ExternalPreExisting
    };
    plan.work_url = origin;
    plan.gh_work_slug = None;
    plan.work_bare_path = None;
    plan.work_start = WorkStart::Repo {
        has_origin: true,
        has_config,
    };
    plan.remote_error = None;
    plan.agent = Some(plan_agent_side(plan, params)?);
    Ok(())
}

/// Point a `--local-remotes` plan at a repo `--adopt` grows.
///
/// The plan's remotes stay the local ones, so the work side is published
/// there as a repo with no origin is, and an origin the repo has is
/// recorded to be replaced: removed, or renamed by `--upstream`,
/// whose name the repo must not have already. Any origin is treated
/// alike, GitHub, another host, or a path, since nothing leaves this
/// machine.
fn plan_test_adopt(
    plan: &mut InitPlan,
    params: &InitParams,
    origin: Option<String>,
    has_config: bool,
) -> Result<(), Box<dyn std::error::Error>> {
    if let Some(name) = &params.upstream {
        if origin.is_none() {
            info!("--upstream {name}: the repo has no origin to keep, so there is nothing to name");
        } else if jj::remote_url(&plan.project_dir, name)?.is_some() {
            return Err(format!(
                "--upstream {name}: the repo has a remote named '{name}' already: name another \
                 with --upstream NAME"
            )
            .into());
        }
    }
    plan.work_start = WorkStart::Repo {
        has_origin: false,
        has_config,
    };
    plan.replaced_origin = origin;
    Ok(())
}

/// Whether init may go on with a target in `state`.
///
/// A fresh init wants an absent target, and `--adopt` an existing
/// one it can grow. A dual workspace has nothing to grow.
///
/// - A plain directory is adopted: both repos are created around its
///   content, which becomes the work repo's first commit. One holding
///   `.claude/` alone is adopted without the flag, the caller passing
///   `adopting` for it.
/// - A repo with no workspace config, or a single-repo workspace, is
///   adopted: the agent side grows beside it, and its history stays.
fn check_target_state(
    dir: &Path,
    state: &adopt::TargetState,
    adopting: bool,
) -> Result<(), Box<dyn std::error::Error>> {
    use adopt::TargetState;
    let dir = dir.display();
    match (state, adopting) {
        (TargetState::Absent, false)
        | (TargetState::PlainDir, true)
        | (TargetState::Por, true)
        | (TargetState::SingleRepo, true) => Ok(()),
        (TargetState::Absent, true) => {
            Err(format!("--adopt: '{dir}' does not exist: drop --adopt to create it").into())
        }
        (TargetState::Dual, _) => Err(format!(
            "'{dir}' is already {}: there is nothing to adopt",
            state.describe()
        )
        .into()),
        (_, false) => Err(format!(
            "'{dir}' already exists and is {}: pass --adopt to grow it into a dual workspace",
            state.describe()
        )
        .into()),
    }
}

/// Split an `owner/name` slug. Errors if the shape is wrong (no `/`
/// or more than one `/`).
fn split_slug(slug: &str) -> Result<(&str, &str), Box<dyn std::error::Error>> {
    let parts: Vec<&str> = slug.split('/').collect();
    if parts.len() != 2 || parts[0].is_empty() || parts[1].is_empty() {
        return Err(format!("unexpected GitHub slug '{slug}' (want 'owner/name')").into());
    }
    Ok((parts[0], parts[1]))
}

#[cfg(test)]
mod tests;
