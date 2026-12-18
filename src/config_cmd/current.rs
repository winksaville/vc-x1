//! The `config current` subcommand: print config files as they are
//! written, the file asked for and nothing else.
//!
//! - The target is `-s`, `work`, `agent`, `both`, `user`, or `all`, or
//!   `w`, `a`, `b`, or `u` ([`super::parse_config_scope`]), or any number of
//!   paths, and `config.current.scope` when neither is given, the work
//!   config unless a config says ([`super::configured_scope`]).
//! - One file prints as it is, so its output is the file. Several
//!   each print under a heading naming their label and path, a blank
//!   line between, as `head` does with more than one file.
//! - `-k toml` prints what a `.md` config's `toml` fences hold, the
//!   TOML vc-x1 parses, every other line blank, so a line number in a
//!   parse error is the file's. A TOML config prints as it is, as does
//!   any file with `-k md`.
//! - A side with no config file, no agent repo, or no user config is a
//!   note and skipped, and a path that cannot be read is an error.
//! - What a config may hold is `config default`'s, not this.

use std::path::{Path, PathBuf};

use clap::{Args, ValueHint};
use log::info;

use super::output::{Doc, OutputArgs, write_docs};
use super::{ConfigScope, ConfigTarget, Form, Target, Verb, parse_config_scope, parse_form};
use crate::common::{bot_repo_path, find_workspace_root};
use crate::config_md::vc_config_path;
use crate::context::Context;
use crate::logging::VERBATIM;
use crate::options_flags::scope::Side;
use crate::subcommand::SubcommandRunner;

/// `config current`'s arguments: `-s` for which configs or paths, the
/// two exclusive, `config.current.scope` when neither, and `-k` for the
/// form.
#[derive(Args, Debug)]
pub struct CurrentArgs {
    /// Which configs: `work`, `agent`, `both`, `user`, or `all`, or
    /// `w`, `a`, `b`, or `u` [default: config.current.scope, else work]
    #[arg(
        short = 's',
        long,
        value_name = "SCOPE",
        value_parser = parse_config_scope,
        conflicts_with = "paths"
    )]
    pub scope: Option<ConfigScope>,

    /// The form: `md`, each file as written, or `toml`, what a `.md`
    /// config's `toml` fences hold, line numbers kept [default: md]
    #[arg(short = 'k', long, value_name = "FORM", value_parser = parse_form)]
    pub kind: Option<Form>,

    /// Config files by path, each printed as it is
    #[arg(value_name = "PATH", value_hint = ValueHint::FilePath)]
    pub paths: Vec<PathBuf>,

    #[command(flatten)]
    pub output: OutputArgs,
}

/// Inputs to the `config current` op, flat, owned, clap-free.
pub struct CurrentParams {
    pub target: Target,
    /// `-k toml`: a `.md` config's fences' TOML, not the file.
    pub toml: bool,
    /// `-o`: where to write, stdout when not given.
    pub output: OutputArgs,
}

impl SubcommandRunner for CurrentArgs {
    type Params = CurrentParams;

    /// Resolve the target, the default left for `run`, which reads
    /// the configs.
    fn to_params(&self) -> Result<Self::Params, String> {
        Ok(CurrentParams {
            target: Target::of(&self.scope, &self.paths),
            toml: self.kind == Some(Form::Toml),
            output: self.output.clone(),
        })
    }

    /// Run the `config current` op.
    fn run(ctx: &mut Context, params: &Self::Params) -> Result<(), Box<dyn std::error::Error>> {
        current(ctx, params)
    }
}

/// Print each target file as it is written, or with `-k toml` the TOML
/// it holds.
pub fn current(ctx: &Context, params: &CurrentParams) -> Result<(), Box<dyn std::error::Error>> {
    let root = find_workspace_root();
    let target = params.target.resolve(Verb::Current, ctx, root.as_deref())?;
    let mut files = files_of(&target.configs, root.as_deref())?;
    if target.user {
        let path = crate::config::config_path()?;
        if path.exists() {
            files.push(("user config", path));
        } else {
            info!("user config: no {}, skipping", path.display());
        }
    }
    let mut docs = Vec::new();
    for (label, path) in &files {
        let text = std::fs::read_to_string(path)
            .map_err(|e| format!("config current: {}: {e}", path.display()))?;
        let fenced = params.toml && path.extension().is_some_and(|e| e == "md");
        let text = if fenced {
            crate::md_fence::md_to_toml(&text)
                .map_err(|e| format!("config current: {}: {e}", path.display()))?
        } else {
            text
        };
        docs.push(Doc {
            file_name: file_name(label, path, fenced),
            text,
            source: Some(path.clone()),
        });
    }
    if params.output.output.is_some() {
        return write_docs("current", &params.output, &docs);
    }
    let headed = files.len() > 1;
    for (i, ((label, path), doc)) in files.iter().zip(&docs).enumerate() {
        if headed {
            if i > 0 {
                info!(target: VERBATIM, "");
            }
            info!(target: VERBATIM, "config current: {label} {}", path.display());
        }
        for line in doc.text.lines() {
            info!(target: VERBATIM, "{line}");
        }
    }
    Ok(())
}

/// The name a file is written under in a `-o` directory: a side's
/// config by its side, `work`, `agent`, or `user`, a path by its own
/// name, and `.toml` the extension of what `-k toml` made of a `.md`.
fn file_name(label: &str, path: &Path, fenced: bool) -> String {
    let stem = match label {
        "work config" => "work".to_string(),
        "agent config" => "agent".to_string(),
        "user config" => "user".to_string(),
        _ => path
            .file_stem()
            .map(|s| s.to_string_lossy().into_owned())
            .unwrap_or_else(|| "config".into()),
    };
    let ext = match (fenced, path.extension()) {
        (true, _) => "toml".to_string(),
        (false, Some(ext)) => ext.to_string_lossy().into_owned(),
        (false, None) => String::new(),
    };
    if ext.is_empty() {
        stem
    } else {
        format!("{stem}.{ext}")
    }
}

/// The files `configs` names, each with its label: a side's config
/// file found in the workspace at `root`, or a path as given.
fn files_of(
    configs: &ConfigTarget,
    root: Option<&Path>,
) -> Result<Vec<(&'static str, PathBuf)>, Box<dyn std::error::Error>> {
    match configs {
        ConfigTarget::Paths(paths) => {
            Ok(paths.iter().map(|p| ("config file", p.clone())).collect())
        }
        ConfigTarget::Default => Err("config current: the default scope is not resolved".into()),
        ConfigTarget::Scope(scope) if scope.0.is_empty() => Ok(Vec::new()),
        ConfigTarget::Scope(scope) => {
            let Some(root) = root else {
                return Err(
                    "config current: not inside a workspace, so `-s` names no file: give a path"
                        .into(),
                );
            };
            let mut files = Vec::new();
            for side in &scope.0 {
                let (label, dir) = match side {
                    Side::Work => ("work config", Some(root.to_path_buf())),
                    Side::Bot => ("agent config", bot_repo_path(root)?),
                };
                let Some(dir) = dir else {
                    info!("{label}: no agent repo configured, skipping");
                    continue;
                };
                match vc_config_path(&dir)? {
                    Some(path) => files.push((label, path)),
                    None => info!("{label}: no config file in {}, skipping", dir.display()),
                }
            }
            Ok(files)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Cli, Commands};
    use clap::Parser;

    /// The params `args` parse to.
    fn parse(args: &[&str]) -> CurrentParams {
        match Cli::try_parse_from(args).expect("parses").command {
            Some(Commands::Config(super::super::ConfigGroupArgs {
                command: super::super::ConfigCommand::Current(a),
            })) => a.to_params().expect("params"),
            _ => panic!("expected config current"),
        }
    }

    /// `current` takes any number of paths, `-s` exclusive with them, and
    /// alone leaves the scope to the configs.
    #[test]
    fn current_takes_paths_or_a_scope() {
        let configs = |args: &[&str]| parse(args).target.configs;
        assert_eq!(
            configs(&["vc-x1", "config", "current"]),
            ConfigTarget::Default
        );
        assert_eq!(
            configs(&["vc-x1", "config", "current", "a.md", "b.md"]),
            ConfigTarget::Paths(vec!["a.md".into(), "b.md".into()])
        );
        assert!(Cli::try_parse_from(["vc-x1", "config", "current", "-s", "w", "a.md"]).is_err());
    }

    /// `-s user`, `-s u`, or `-su` is the user config alone and `-s all`
    /// both repos' and the user config, neither with a path, and `-k
    /// toml` the fences' TOML.
    #[test]
    fn user_and_all_are_scopes() {
        let target = |args: &[&str]| parse(args).target;
        let repos =
            |sides: Vec<Side>| ConfigTarget::Scope(crate::options_flags::scope::Scope(sides));
        assert_eq!(
            target(&["vc-x1", "config", "current", "-s", "user"]),
            Target {
                configs: repos(vec![]),
                user: true
            }
        );
        for u in [
            &["vc-x1", "config", "current", "-s", "u"][..],
            &["vc-x1", "config", "current", "-su"][..],
        ] {
            assert_eq!(
                target(u),
                Target {
                    configs: repos(vec![]),
                    user: true
                },
                "{u:?}"
            );
        }
        assert_eq!(
            target(&["vc-x1", "config", "current", "-s", "all"]),
            Target {
                configs: repos(vec![Side::Work, Side::Bot]),
                user: true
            }
        );
        assert_eq!(
            target(&["vc-x1", "config", "current", "-s", "b"]),
            Target {
                configs: repos(vec![Side::Work, Side::Bot]),
                user: false
            }
        );
        assert!(Cli::try_parse_from(["vc-x1", "config", "current", "-s", "all", "a.md"]).is_err());
        assert!(parse(&["vc-x1", "config", "current", "-k", "toml"]).toml);
        assert!(!parse(&["vc-x1", "config", "current", "-k", "md"]).toml);
    }

    /// A file `-o` writes into a directory is named by its side, or a
    /// path by its own name, `.toml` when `-k toml` made it TOML.
    #[test]
    fn a_written_file_is_named_by_its_side() {
        let p = |s: &str| PathBuf::from(s);
        assert_eq!(
            file_name("work config", &p("/w/.vc-config.md"), false),
            "work.md"
        );
        assert_eq!(
            file_name("work config", &p("/w/.vc-config.md"), true),
            "work.toml"
        );
        assert_eq!(
            file_name("agent config", &p("/a/.vc-config.toml"), false),
            "agent.toml"
        );
        assert_eq!(
            file_name("user config", &p("/u/config.toml"), false),
            "user.toml"
        );
        assert_eq!(file_name("config file", &p("x/c.md"), false), "c.md");
        assert_eq!(file_name("config file", &p("x/c.md"), true), "c.toml");
    }
}
