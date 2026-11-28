//! `vc-x1 clone`: clone a repo (URL or local path) into a workspace.
//!
//! - Default (`-s both`): dual-repo layout: clones the work repo,
//!   takes the agent-repo's name from the cloned config's
//!   `[remote] agent-repo` (derived from its `repos.agent` when the
//!   key is absent, see [`derive_agent_repo`]),
//!   clones the agent side into the dir the cloned `repos.agent`
//!   names, creates the Claude Code symlink. Both sides must
//!   succeed.
//! - `-s por`: single repo into `<target>`. No agent repo, no
//!   symlink.
//!
//! TARGET shapes (all routed through `parse_target`): a URL or a
//! local path (`./X`, `/X`, `~/X`, `.`, `..`). Path-form is
//! symmetric with `git clone /local/bare.git`, useful for fixtures
//! and CI scratch dirs.
//!
//! `clone_one` and `clone_dual` are `pub(crate)` so init's `-3`
//! reshape can reuse them for the "URL exists -> clone" preflight
//! path (per `notes/chores/chores-08.md > init + clone redesign`).

use std::path::Path;

use clap::{Args, ValueHint};
use log::{info, warn};

use crate::context::Context;
use crate::jj;
use crate::options_flags::dry_run::DryRunFlag;
use crate::options_flags::por::PorFlag;
use crate::subcommand::SubcommandRunner;
use crate::symlink;
use crate::url::{Target, agent_url, derive_agent_repo, derive_name, parse_target};

/// CLI args for `vc-x1 clone`.
#[derive(Args, Debug)]
pub struct CloneArgs {
    /// Source to clone: URL or local path.
    ///
    /// - URL: `git@host:owner/name(.git)?`, `https://...(.git)?`
    /// - A slashed source with no path prefix (`owner/name`) is
    ///   refused: it reads equally as a path and as the retired
    ///   owner/name shorthand, so pass `./owner/name` or a URL.
    /// - Local path: `./X`, `../X`, `/X`, `~/X`, `~`, `.`, `..`
    ///   (passed directly to `git clone`)
    #[arg(value_name = "FROM", value_hint = ValueHint::AnyPath, verbatim_doc_comment)]
    pub target: String,

    /// Retired: the name of the older `FROM NAME`, now `--name`,
    /// refused naming it.
    #[arg(value_name = "RETIRED", hide = true)]
    pub retired_name: Option<String>,

    /// Retired: the source, now the positional FROM, refused naming it.
    #[arg(long = "from", value_name = "RETIRED", hide = true)]
    pub retired_from: Option<String>,

    /// Destination dir name in cwd [default: derived from FROM]
    #[arg(long = "name", value_name = "NAME")]
    pub name: Option<String>,

    /// Flatten of the shared [`PorFlag`] leaf: `-s por` switches
    /// the clone shape from dual (`both`, the default) to single
    /// repo.
    #[command(flatten)]
    pub por: PorFlag,

    /// Flatten of the shared [`DryRunFlag`] leaf.
    #[command(flatten)]
    pub dry_run: DryRunFlag,
}

/// Inputs to the clone op, flat, owned, clap-free.
///
/// - `target`: FROM, the source (URL or local path).
/// - `name`: optional `--name` override for the destination dir.
/// - `por`: `-s` resolved, `true` for `por`, a plain single repo,
///   `false` for `both` (default), a dual workspace.
/// - `dry_run`: `--dry-run`.
pub struct CloneParams {
    pub target: String,
    pub name: Option<String>,
    pub por: bool,
    pub dry_run: bool,
}

impl From<&CloneArgs> for CloneParams {
    /// Convert clap-derived `CloneArgs` into the flat `CloneParams`
    /// (total: every field copies straight over).
    fn from(a: &CloneArgs) -> Self {
        Self {
            target: a.target.clone(),
            name: a.name.clone(),
            por: a.por.is_por(),
            dry_run: a.dry_run.value,
        }
    }
}

impl SubcommandRunner for CloneArgs {
    type Params = CloneParams;

    /// Refuse the retired `--from`, the older `FROM NAME`, and `--por`,
    /// else delegate to
    /// the `From<&CloneArgs>` impl above.
    fn to_params(&self) -> Result<Self::Params, String> {
        crate::options_flags::retired_flag::refuse_any(
            "clone",
            &[("--from", self.retired_from.is_some())],
            "FROM [--name NAME]",
        )?;
        if let Some(name) = &self.retired_name {
            return Err(crate::options_flags::retired_positional::refusal(
                "clone", name, "--name",
            ));
        }
        self.por.check("clone")?;
        Ok(CloneParams::from(self))
    }

    /// Run the existing `clone_repo` op.
    fn run(ctx: &mut Context, params: &Self::Params) -> Result<(), Box<dyn std::error::Error>> {
        clone_repo(ctx, params)
    }
}

/// Top-level clone driver.
///
/// - Resolves TARGET to a concrete clone source (URL or path).
/// - Determines destination dir name (`[NAME]` override or
///   `derive_name(TARGET)`).
/// - Pre-checks target dir doesn't exist.
/// - Dispatches to `clone_one` (POR) or `clone_dual` (work,bot).
///
/// `ctx` is unused today (clone reads neither user config nor the
/// `--log` path), and is present for the uniform subcommand-layer
/// signature.
pub fn clone_repo(_ctx: &Context, params: &CloneParams) -> Result<(), Box<dyn std::error::Error>> {
    log::debug!("clone: enter");

    let parsed = parse_target(&params.target)?;
    let source = match parsed {
        Target::Url(u) => u,
        Target::Path(p) => p.to_str().ok_or("path is not valid UTF-8")?.to_string(),
        Target::BareName(n) => {
            return Err(format!(
                "'{n}' is a bare name and clone has no config-driven defaults. Use a full \
                 URL, or './{n}' for a local path"
            )
            .into());
        }
    };

    let name = match &params.name {
        Some(n) => n.clone(),
        None => derive_name(&params.target)?,
    };
    // NAME may be a path, `./name`, which a plain join keeps as
    // `…/./name`: the symlink named from that would never match the
    // one Claude Code looks for.
    let parent_dir = std::env::current_dir()?;
    let project_dir = crate::common::normalize_path(&parent_dir.join(&name));

    if project_dir.exists() {
        return Err(format!("'{}' already exists", project_dir.display()).into());
    }

    if params.dry_run {
        info!("Dry run, would execute:");
        if params.por {
            info!("  1. clone --colocate {source} {name}");
        } else {
            info!("  1. clone --colocate {source} {name}");
            info!("  2. clone --colocate <agent-repo URL> {name}/<repos.agent>");
            info!(
                "     (the URL's last segment is the cloned [remote] agent-repo, or, without \
                 one, the last component of repos.agent, appended to the work name when \
                 dot-led)"
            );
            info!("  3. Create Claude Code symlink");
        }
        return Ok(());
    }

    if params.por {
        clone_one(&source, &project_dir)?;
        info!("");
        info!("Done! Project cloned to {}", project_dir.display());
        info!("  Work repo: {}", project_dir.display());
    } else {
        clone_dual(&source, &project_dir)?;
    }

    log::debug!("clone: exit");
    Ok(())
}

/// Clone a single repo (`jj git clone --colocate`
/// semantics) and verify bookmark tracking.
///
/// - `source` is the clone source (URL or local path, a relative
///   path resolving against the process cwd).
/// - `target_dir` is the destination working repo location.
///
/// The facade's clone does git clone + jj init + automatic
/// bookmark tracking in one step (unlike colocate-after-bare-git-clone,
/// which needs explicit `jj bookmark track`). The `verify_tracking`
/// call asserts the post-clone state matches expectations.
pub(crate) fn clone_one(source: &str, target_dir: &Path) -> Result<(), Box<dyn std::error::Error>> {
    info!("Cloning {source} -> {}...", target_dir.display());
    jj::git_clone_colocated(source, target_dir)?;
    crate::common::verify_tracking(target_dir, "main")?;
    Ok(())
}

/// Orchestrate a dual-repo clone: work via `clone_one`, bot via
/// `clone_one` (no graceful skip: both sides required by the
/// default dual shape, and users who want work-only pass `-s por`),
/// then create the Claude Code symlink.
pub(crate) fn clone_dual(
    work_source: &str,
    target_dir: &Path,
) -> Result<(), Box<dyn std::error::Error>> {
    clone_one(work_source, target_dir)?;
    // The local bot dir name comes from the *cloned* work repo's
    // config (`repos.agent`), so a workspace that chose a
    // non-`.claude` dir round-trips through clone. A legacy-schema
    // config (which the resolvers reject) is honored here: clone
    // is where an old repo first arrives, so it completes with the
    // legacy-declared bot dir and a warning pointing at the
    // [repos] rewrite. No accepted `repos.agent`, whether the key
    // is absent, misspelled, or the file does not parse, is one
    // error: a dual clone was asked for and the config does not
    // declare one, so the work clone stays as a POR and the error
    // says what to do. Any command run there prints the precise
    // rejection.
    let no_agent = || -> Box<dyn std::error::Error> {
        format!(
            "cloned the work-repo, but its {} [repos].agent is missing, so no agent-repo \
             was cloned.\nAdd it, or rename repos.bot to repos.agent if the config is \
             pre-0.80.0.",
            crate::config_md::VC_CONFIG_MD
        )
        .into()
    };
    // The agent-repo's remote name comes from the same cloned
    // config's `[remote] agent-repo`, so the derivation waits for the
    // work clone too. It is read only where `configured_bot_dir`
    // accepted the config: the legacy branch got here because the
    // `[repos]` config was rejected, and a rejected config has no key
    // to read. Without the key the name is derived from the bot dir,
    // which every branch has.
    let (bot_dir, agent_repo) = match crate::common::configured_bot_dir(target_dir) {
        Ok(Some(p)) => (p, crate::common::configured_agent_repo(target_dir)?),
        Ok(None) => return Err(no_agent()),
        Err(_) => match crate::legacy_vc_config::configured_bot_dir(target_dir) {
            Some(p) => {
                warn!(
                    "cloned work repo uses a legacy .vc-config.toml schema; \
                     continuing with its declared bot dir '{}'. Update both \
                     sides' configs to the [repos] registry: any vc-x1 \
                     command in the workspace prints the exact rewrite",
                    p.display()
                );
                (p, None)
            }
            None => return Err(no_agent()),
        },
    };
    let agent_repo = match agent_repo {
        Some(name) => name,
        None => derive_agent_repo(work_source, &bot_dir)?,
    };
    let bot_source = agent_url(work_source, &agent_repo);
    // A relative local-path TARGET resolves against the process
    // cwd for both sides (the facade absolutizes it before it is
    // stored), which is what the old spawn's explicit `parent_dir`
    // cwd guaranteed (bugs.md #2).
    clone_one(&bot_source, &bot_dir)?;
    info!("Creating Claude Code symlink...");
    let sl = symlink::install(target_dir)?;

    info!("");
    info!("Done! Project cloned to {}", target_dir.display());
    info!("  Work repo:    {}", target_dir.display());
    info!("  Bot repo:     {}", bot_dir.display());
    info!(
        "  Symlink:      {} -> {}",
        sl.symlink_path.display(),
        sl.abs_target.display()
    );

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Cli, Commands};
    use clap::Parser;

    fn parse(args: &[&str]) -> CloneArgs {
        let cli = Cli::try_parse_from(args).unwrap();
        match cli.command {
            Some(Commands::Clone(a)) => a,
            _ => panic!("expected Clone"),
        }
    }

    fn parse_err(args: &[&str]) -> String {
        Cli::try_parse_from(args).unwrap_err().to_string()
    }

    #[test]
    fn defaults() {
        let args = parse(&["vc-x1", "clone", "owner/repo"]);
        assert_eq!(args.target, "owner/repo");
        assert!(args.name.is_none());
        assert!(!args.por.is_por());
        assert!(!args.dry_run.value);
    }

    #[test]
    fn with_name() {
        let args = parse(&["vc-x1", "clone", "owner/repo", "--name", "my-dir"]);
        assert_eq!(args.target, "owner/repo");
        assert_eq!(args.name.as_deref(), Some("my-dir"));
    }

    #[test]
    fn all_opts() {
        let args = parse(&[
            "vc-x1",
            "clone",
            "owner/repo",
            "--name",
            "my-dir",
            "-s",
            "por",
            "--dry-run",
        ]);
        assert_eq!(args.target, "owner/repo");
        assert_eq!(args.name.as_deref(), Some("my-dir"));
        assert!(args.por.is_por());
        assert!(args.dry_run.value);
    }

    #[test]
    fn missing_target() {
        let err = parse_err(&["vc-x1", "clone"]);
        assert!(err.contains("<FROM>"), "{err}");
    }

    #[test]
    fn por_scope() {
        let args = parse(&["vc-x1", "clone", "owner/repo", "-s", "por"]);
        assert!(args.por.is_por());
    }

    /// The retired `--from`, the older `FROM NAME`, and `--por` parse,
    /// hidden, and are refused naming their forms.
    #[test]
    fn the_retired_forms_are_refused_naming_their_forms() {
        let err = parse(&["vc-x1", "clone", "./b.git", "cl"])
            .to_params()
            .err();
        let err = err.expect("refused");
        assert!(err.ends_with("`--name cl`"), "{err}");
        let err = parse(&["vc-x1", "clone", "x", "--from", "./b.git"])
            .to_params()
            .err();
        let err = err.expect("refused");
        assert!(err.contains("`clone FROM [--name NAME]`"), "{err}");
        let err = parse(&["vc-x1", "clone", "./b.git", "--por"])
            .to_params()
            .err();
        let err = err.expect("refused");
        assert!(err.ends_with("`--scope por`"), "{err}");
    }

    #[test]
    fn target_path_form_accepted() {
        let args = parse(&["vc-x1", "clone", "/tmp/foo.git"]);
        assert_eq!(args.target, "/tmp/foo.git");
    }

    #[test]
    fn target_relative_path_form_accepted() {
        let args = parse(&["vc-x1", "clone", "./bare.git"]);
        assert_eq!(args.target, "./bare.git");
    }

    // Unit tests for derive_name / derive_agent_repo / agent_url
    // live in src/url.rs alongside the lifted functions.
}
