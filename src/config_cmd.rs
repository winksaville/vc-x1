//! The `config` subcommand: print the settable config schema for a
//! target config file, in the form that file takes.
//!
//! - Read-only. Consumes `crate::config_schema::schema()`: the
//!   single source of truth for every settable key.
//! - The target is `-s work|agent|work,agent` (both by default), or
//!   `--file PATH`, an explicit config file. The user config
//!   (`~/.config/vc-x1/config.toml`) has no keyword: reach it by
//!   `--file` and its path.
//! - A `.md` config gets the file `init` writes
//!   ([`crate::config_md::render_file`]), and any other file the
//!   `#` lines of a TOML one, sshd_config style, so each is ready to
//!   paste into its file. A repo with no config file is shown `.md`,
//!   the one `init` writes.
//! - `-s` picks the keys that repo's config may hold. A path does not
//!   say which repo's it is, so it gets the whole schema: no guessing
//!   what kind of file the path names.

use std::collections::HashMap;
use std::path::{Path, PathBuf};

use clap::{Args, ValueHint};

use log::info;

use crate::common::{configured_bot_dir, find_workspace_root};
use crate::config_md::{VC_CONFIG_MD, load_file, render_file, vc_config_path};
use crate::config_schema::{Home, by_table, render_key_block, schema};
use crate::context::Context;
use crate::init::ConfigRole;
use crate::logging::VERBATIM;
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
    /// Whose config: the work repo's, `work`, the agent repo's,
    /// `agent`, or both, `work,agent` [default: work,agent]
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
    /// Whose config to print: a repo's, both by default, or a file's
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

/// The keys an entry shows active, at the config's own value: the ones
/// `init` sets, which say what the workspace's repos are.
const ACTIVE: [&str; 3] = ["repos.work", "repos.agent", "remote.agent-repo"];

/// The config one listing is about.
struct Listing {
    /// Whose config it is, `work` or `agent`, `None` for a path's.
    repo: Option<&'static str>,
    /// The config's path.
    path: String,
    /// Whether the keys are shown as entries, the form of a `.md`
    /// config, or as a TOML file's `#` lines.
    markdown: bool,
    /// Which keys the config may hold, by their homes.
    holds: fn(&[Home]) -> bool,
    /// The [`ACTIVE`] keys' values, by key path, for the entries.
    values: HashMap<&'static str, String>,
}

impl Listing {
    /// The listing for the config of the repo at `dir`, `None` when the
    /// workspace names no such repo, `place` then standing for its
    /// directory.
    ///
    /// - A `.md` config gives the values of its own [`ACTIVE`] keys, so
    ///   the entries are the ones `init` wrote it with.
    /// - With no config file the values are `sample`'s.
    /// - Two config files in `dir`, or one that does not read, is an
    ///   error, as everywhere a config is read.
    fn of_repo(
        repo: &'static str,
        dir: Option<&Path>,
        place: &str,
        holds: fn(&[Home]) -> bool,
        sample: ConfigRole,
    ) -> Result<Self, Box<dyn std::error::Error>> {
        let found = match dir {
            Some(dir) => vc_config_path(dir)?,
            None => None,
        };
        let path = match (&found, dir) {
            (Some(path), _) => path.display().to_string(),
            (None, Some(dir)) => dir.join(VC_CONFIG_MD).display().to_string(),
            (None, None) => format!("{place}/{VC_CONFIG_MD}"),
        };
        let markdown = found.as_deref().is_none_or(is_markdown);
        let file = match &found {
            Some(path) if markdown => Some(load_file(path)?),
            _ => None,
        };
        let value = |key: &str| match &file {
            Some(map) => map.get(key).cloned(),
            None => sample.active_value(key).map(str::to_string),
        };
        Ok(Self {
            repo: Some(repo),
            path,
            markdown,
            holds,
            values: ACTIVE
                .into_iter()
                .filter_map(|key| Some((key, value(key)?)))
                .collect(),
        })
    }

    /// The listing for `--file PATH`: every key, none active, the file
    /// not opened.
    fn of_path(path: &Path) -> Self {
        Self {
            repo: None,
            path: path.display().to_string(),
            markdown: is_markdown(path),
            holds: in_any,
            values: HashMap::new(),
        }
    }

    /// Render the listing in its form.
    ///
    /// - A `.md` config's is a whole config file
    ///   ([`crate::config_md::render_file`]), so it differs from the one
    ///   `init` wrote in the line saying which file it is alone.
    /// - A TOML config's is its label, then its keys, a blank line last.
    fn render(&self) -> String {
        if self.markdown {
            let version = env!("CARGO_PKG_VERSION");
            let lead = match self.repo {
                Some(repo) => format!(
                    "The {repo} repo's `{}`, as vc-x1 {version} `init` writes it. Settings made since are not shown.",
                    self.path
                ),
                None => format!(
                    "Every settable key, for `{}`, from vc-x1 {version}.",
                    self.path
                ),
            };
            let value = |key: &str| self.values.get(key).map(String::as_str);
            return render_file(&lead, self.holds, value);
        }
        let label = match self.repo {
            Some(repo) => format!("{repo}: {}", self.path),
            None => self.path.clone(),
        };
        let mut out = format!("# -- {label} --\n");
        for (table, keys) in by_table(schema().iter().filter(|k| (self.holds)(k.homes))) {
            out.push_str(&format!("[{table}]\n"));
            out.extend(keys.into_iter().map(render_key_block));
        }
        out.push('\n');
        out
    }
}

/// True when `path` names a markdown config, by its extension, as
/// [`load_file`] reads one.
fn is_markdown(path: &Path) -> bool {
    path.extension().is_some_and(|e| e == "md")
}

/// What opens the listings of TOML configs.
const TOML_INTRO: &str = concat!(
    "# vc-x1 settable config keys (from vc-x1 ",
    env!("CARGO_PKG_VERSION"),
    ")
# Keys below are shown at their built-in default (commented
# unless required); run `vc-x1 check config` to check a
# config file's keys against this schema.

"
);

/// Render the settable config schema for `target`: a listing per repo
/// `-s` names, or one for `--file`'s path. A blank line parts a
/// markdown listing from the next, and the TOML intro opens the TOML
/// ones.
fn render_schema(
    target: &ConfigTarget,
    root: Option<&Path>,
) -> Result<String, Box<dyn std::error::Error>> {
    let listings = match target {
        ConfigTarget::Scope(scope) => scope
            .0
            .iter()
            .map(|side| match side {
                Side::Work => {
                    let sample = ConfigRole::DualWork {
                        agent_dir: ".agent-session",
                        agent_repo: Some("myproject.agent-session"),
                    };
                    Listing::of_repo("work", root, "<root>", in_work_side, sample)
                }
                Side::Bot => {
                    let agent = root.and_then(|r| configured_bot_dir(r).ok().flatten());
                    let place = "<root>/<agent-dir>";
                    let sample = ConfigRole::DualBot;
                    Listing::of_repo("agent", agent.as_deref(), place, in_bot_side, sample)
                }
            })
            .collect::<Result<Vec<_>, _>>()?,
        ConfigTarget::Path(path) => vec![Listing::of_path(path)],
    };

    let mut out = String::new();
    let mut previous: Option<&Listing> = None;
    for listing in &listings {
        if previous.is_some_and(|l| l.markdown) {
            out.push('\n');
        }
        if !listing.markdown && previous.is_none_or(|l| l.markdown) {
            out.push_str(TOML_INTRO);
        }
        out.push_str(&listing.render());
        previous = Some(listing);
    }
    Ok(out)
}

/// Print the settable config schema for the target, as it is, since it
/// is a config file's text.
pub fn config(_ctx: &Context, params: &ConfigParams) -> Result<(), Box<dyn std::error::Error>> {
    let root = find_workspace_root();
    for line in render_schema(&params.target, root.as_deref())?.lines() {
        info!(target: VERBATIM, "{line}");
    }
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

    /// `work` or `agent`'s listing in the workspace at `root`.
    fn listed(side: Side, root: &Path) -> String {
        render_schema(&ConfigTarget::Scope(Scope(vec![side])), Some(root)).unwrap()
    }

    /// A config file's lines but the third, the one that says which
    /// file it is.
    fn but_lead(text: &str) -> Vec<&str> {
        let lines = text.split('\n').enumerate();
        lines.filter(|(i, _)| *i != 2).map(|(_, l)| l).collect()
    }

    /// In a workspace as `init` writes it, each repo's listing is its
    /// own file but for the third line, its end included. A value set
    /// since is shown for the active keys alone.
    #[test]
    fn a_markdown_config_is_shown_as_the_file_init_wrote() {
        let root = std::env::temp_dir().join(format!("vcx1-config-md-{}", std::process::id()));
        let agent = root.join(".sessions");
        std::fs::create_dir_all(&agent).unwrap();
        let work_text = crate::init::render_vc_config(ConfigRole::DualWork {
            agent_dir: ".sessions",
            agent_repo: Some("proj.sessions"),
        });
        let agent_text = crate::init::render_vc_config(ConfigRole::DualBot);
        std::fs::write(root.join(VC_CONFIG_MD), &work_text).unwrap();
        std::fs::write(agent.join(VC_CONFIG_MD), &agent_text).unwrap();

        let work = listed(Side::Work, &root);
        assert_eq!(but_lead(&work), but_lead(&work_text));
        let named = format!(
            "\n\nThe work repo's `{}/.vc-config.md`, as ",
            root.display()
        );
        assert!(work.contains(&named), "{work}");
        assert_eq!(but_lead(&listed(Side::Bot, &root)), but_lead(&agent_text));
        let both = ConfigTarget::Scope(Scope(vec![Side::Work, Side::Bot]));
        assert_eq!(
            render_schema(&both, Some(&root)).unwrap(),
            format!("{work}\n{}", listed(Side::Bot, &root))
        );

        let edited = work_text.replace("\n# col-width = 68\n", "\ncol-width = 40\n");
        assert_ne!(edited, work_text);
        std::fs::write(root.join(VC_CONFIG_MD), edited).unwrap();
        assert_eq!(but_lead(&listed(Side::Work, &root)), but_lead(&work_text));
        let _ = std::fs::remove_dir_all(&root);
    }

    /// Each repo's listing takes the form of its own file.
    #[test]
    fn each_repo_is_shown_in_the_form_of_its_file() {
        let root = std::env::temp_dir().join(format!("vcx1-config-mix-{}", std::process::id()));
        let agent = root.join(".sessions");
        std::fs::create_dir_all(&agent).unwrap();
        let toml = "[repos]\nwork = \".\"\nagent = \".sessions\"\n";
        std::fs::write(root.join(".vc-config.toml"), toml).unwrap();
        let agent_text = crate::init::render_vc_config(ConfigRole::DualBot);
        std::fs::write(agent.join(VC_CONFIG_MD), &agent_text).unwrap();

        let both = ConfigTarget::Scope(Scope(vec![Side::Work, Side::Bot]));
        let out = render_schema(&both, Some(&root)).unwrap();
        let (work, agent_out) = out.split_at(out.find("# vc-x1 config file\n").unwrap());
        assert!(work.starts_with(TOML_INTRO), "{work}");
        assert!(
            work.contains("\n#   used by: ") && !work.contains("```"),
            "{work}"
        );
        assert_eq!(but_lead(agent_out), but_lead(&agent_text));
        let _ = std::fs::remove_dir_all(&root);
    }

    /// A path's extension says its form, and the file is not opened: a
    /// `.md` one is every key's entry, none active.
    #[test]
    fn a_path_is_shown_in_the_form_its_extension_names() {
        let shown = |path: &str| render_schema(&ConfigTarget::Path(path.into()), None).unwrap();
        let md = shown("absent/.vc-config.md");
        assert!(
            md.contains("\n\nEvery settable key, for `absent/.vc-config.md`, "),
            "{md}"
        );
        assert!(md.contains("\n## [default]\n") && md.contains("\n# work = \".\"\n"));
        assert!(!md.contains("used by: "));
        for path in ["absent/config.toml", "absent/config"] {
            let toml = shown(path);
            assert!(
                toml.contains(&format!("\n# -- {path} --\n[default]\n")),
                "{toml}"
            );
            assert!(toml.contains("\n#   used by: ") && !toml.contains("```"));
        }
    }

    #[test]
    fn home_flag_is_unknown() {
        let err = Cli::try_parse_from(["vc-x1", "config", "--home", "user"])
            .unwrap_err()
            .to_string();
        assert!(err.contains("--home"), "got: {err}");
    }
}
