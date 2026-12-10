//! The `config` subcommand: print the settable config schema for a
//! target config file, grouped by TOML section, sshd_config style.
//!
//! - Read-only. Consumes `crate::config_schema::schema()`: the
//!   single source of truth for every settable key.
//! - The target is `-s work|agent|work,agent` (both by default), or
//!   `--file PATH`, an explicit config file. The user config
//!   (`~/.config/vc-x1/config.toml`) has no keyword: reach it by
//!   `--file` and its path.
//! - The side keywords filter to that side's keys. A path target
//!   carries no side information, so it gets the whole schema: no
//!   guessing what kind of file the path names.

use std::path::{Path, PathBuf};

use clap::{Args, ValueHint};

use log::info;

use crate::common::{configured_bot_dir, find_workspace_root};
use crate::config_schema::{ConfigKey, Home, render_key_block, schema, section_and_leaf};
use crate::context::Context;
use crate::desc_helpers::VC_CONFIG_FILE;
use crate::options_flags::scope::{Scope, Side, parse_scope};
use crate::subcommand::SubcommandRunner;

/// The resolved target: a side keyword set or an explicit
/// config-file path.
///
/// - `Scope`: `work`, `agent`, `work,agent`, `agent,work` (the `--scope`
///   grammar), resolved against the surrounding workspace.
/// - `Path`: anything else, an explicit config file. The only way
///   to reach the user config.
#[derive(Clone, Debug, PartialEq)]
pub enum ConfigTarget {
    Scope(Scope),
    Path(PathBuf),
}

/// The config file(s) a command reads, shared by `config` and
/// `check config`: `-s` for a side or both, `--file` for a path,
/// the two exclusive, both sides when neither.
#[derive(Args, Debug)]
pub struct ConfigTargetArgs {
    /// The workspace side whose config is meant: `work`, `agent`, or
    /// `work,agent` [default: work,agent]
    #[arg(
        short = 's',
        long,
        value_name = "SCOPE",
        value_parser = parse_scope,
        conflicts_with = "file"
    )]
    pub scope: Option<Scope>,

    /// A config file by path, the user config's
    /// (`~/.config/vc-x1/config.toml`) one spelling
    #[arg(long, value_name = "PATH", value_hint = ValueHint::FilePath)]
    pub file: Option<PathBuf>,
}

impl ConfigTargetArgs {
    /// The target `-s` or `--file` names, both sides when neither.
    pub fn target(&self) -> ConfigTarget {
        match (&self.scope, &self.file) {
            (_, Some(file)) => ConfigTarget::Path(file.clone()),
            (Some(scope), None) => ConfigTarget::Scope(scope.clone()),
            (None, None) => ConfigTarget::Scope(Scope(vec![Side::Work, Side::Bot])),
        }
    }
}

#[derive(Args, Debug)]
pub struct ConfigArgs {
    /// What to print: a side's config, both by default, or a file
    #[command(flatten)]
    pub target: ConfigTargetArgs,
}

/// Inputs to the `config` op, flat, owned, clap-free.
///
/// Mirrors `ConfigArgs`: the target `-s` or `--file` resolve to
/// (`target`).
pub struct ConfigParams {
    pub target: ConfigTarget,
}

impl TryFrom<&ConfigArgs> for ConfigParams {
    type Error = String;

    /// Resolve the target.
    fn try_from(a: &ConfigArgs) -> Result<Self, String> {
        Ok(Self {
            target: a.target.target(),
        })
    }
}

impl SubcommandRunner for ConfigArgs {
    type Params = ConfigParams;

    /// Delegate to the `TryFrom<&ConfigArgs>` impl above.
    fn to_params(&self) -> Result<Self::Params, String> {
        ConfigParams::try_from(self)
    }

    /// Run the `config` op.
    fn run(ctx: &mut Context, params: &Self::Params) -> Result<(), Box<dyn std::error::Error>> {
        config(ctx, params)
    }
}

/// A key is settable on the work side if its homes include
/// `Home::WorkspaceCode`.
pub(crate) fn in_work_side(homes: &[Home]) -> bool {
    homes.contains(&Home::WorkspaceCode)
}

/// A key is settable on the bot side if its homes include
/// `Home::WorkspaceBot`.
pub(crate) fn in_bot_side(homes: &[Home]) -> bool {
    homes.contains(&Home::WorkspaceBot)
}

/// Every key: a path target carries no side information, so it
/// prints/validates against the whole schema, no guessing.
pub(crate) fn in_any(_homes: &[Home]) -> bool {
    true
}

/// Print one target group: a divider (`header` verbatim), then each
/// key grouped by section (schema order, first-seen section order),
/// one `[section]` header per section. Each key renders as a
/// multi-line doc-block via `render_key_block` (shared with
/// `crate::init`'s generated `.vc-config.md`).
fn print_group(header: &str, keys: &[&ConfigKey]) {
    info!("# -- {header} --");
    let mut sections: Vec<&str> = Vec::new();
    for key in keys {
        let (section, _leaf) = section_and_leaf(key.path);
        if !sections.contains(&section) {
            sections.push(section);
        }
    }
    for section in sections {
        info!("[{section}]");
        for key in keys {
            let (key_section, _leaf) = section_and_leaf(key.path);
            if key_section != section {
                continue;
            }
            for line in render_key_block(key).lines() {
                info!("{line}");
            }
        }
    }
    info!("");
}

/// The group-hint path for a side's directory: the carrier that
/// actually exists there, falling back to the toml name when the
/// side has none (or holds both).
fn resolved_hint(dir: &Path) -> String {
    match crate::config_md::vc_config_path(dir) {
        Ok(Some(p)) => p.display().to_string(),
        _ => dir.join(VC_CONFIG_FILE).display().to_string(),
    }
}

/// Print the settable config schema for the target: one group per
/// resolved side (keyword target) or one group for the named file
/// (path target), with the resolved file path as the group hint
/// when the workspace provides one.
fn print_schema(params: &ConfigParams, root: Option<&Path>) {
    info!(
        "# vc-x1 settable config keys (from vc-x1 {})",
        env!("CARGO_PKG_VERSION")
    );
    info!("# Keys below are shown at their built-in default (commented");
    info!("# unless required); run `vc-x1 check config` to check a");
    info!("# config file's keys against this schema.");
    info!("");

    let all = schema();
    let group = |pred: fn(&[Home]) -> bool| -> Vec<&ConfigKey> {
        all.iter().filter(|k| pred(k.homes)).collect()
    };

    match &params.target {
        ConfigTarget::Scope(scope) => {
            for side in &scope.0 {
                match side {
                    Side::Work => {
                        let hint = match root {
                            Some(r) => resolved_hint(r),
                            None => format!("<root>/{VC_CONFIG_FILE}"),
                        };
                        print_group(&format!("work: {hint}"), &group(in_work_side));
                    }
                    Side::Bot => {
                        let bot = root.and_then(|r| configured_bot_dir(r).ok().flatten());
                        let hint = match bot {
                            Some(b) => resolved_hint(&b),
                            None => format!("<root>/<agent-dir>/{VC_CONFIG_FILE}"),
                        };
                        print_group(&format!("agent: {hint}"), &group(in_bot_side));
                    }
                }
            }
        }
        ConfigTarget::Path(path) => {
            print_group(&path.display().to_string(), &group(in_any));
        }
    }
}

/// Print the settable config schema for the target.
pub fn config(_ctx: &Context, params: &ConfigParams) -> Result<(), Box<dyn std::error::Error>> {
    let root = find_workspace_root();
    print_schema(params, root.as_deref());
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Cli, Commands};
    use clap::Parser;

    fn parse(args: &[&str]) -> ConfigArgs {
        let cli = Cli::try_parse_from(args).unwrap();
        match cli.command {
            Some(Commands::Config(a)) => a,
            _ => panic!("expected Config"),
        }
    }

    #[test]
    fn no_args_defaults_to_both_sides() {
        let args = parse(&["vc-x1", "config"]);
        assert_eq!(
            args.target.target(),
            ConfigTarget::Scope(Scope(vec![Side::Work, Side::Bot]))
        );
    }

    /// `-s` names a side, `--file` a path, and the two are exclusive.
    #[test]
    fn the_target_is_a_flag() {
        let args = parse(&["vc-x1", "config", "-s", "work"]);
        assert_eq!(
            args.target.target(),
            ConfigTarget::Scope(Scope(vec![Side::Work]))
        );
        let args = parse(&["vc-x1", "config", "--file", "../foo/.vc-config.toml"]);
        assert_eq!(
            args.target.target(),
            ConfigTarget::Path(PathBuf::from("../foo/.vc-config.toml"))
        );
        assert!(Cli::try_parse_from(["vc-x1", "config", "-s", "work", "--file", "x"]).is_err());
    }

    /// A positional target is a clap error, `-s` and `--file` naming it.
    #[test]
    fn a_positional_target_is_an_error() {
        assert!(Cli::try_parse_from(["vc-x1", "config", "agent"]).is_err());
        assert!(Cli::try_parse_from(["vc-x1", "config", "--validate"]).is_err());
    }

    #[test]
    fn home_flag_is_unknown() {
        let err = Cli::try_parse_from(["vc-x1", "config", "--home", "user"])
            .unwrap_err()
            .to_string();
        assert!(err.contains("--home"), "got: {err}");
    }
}
