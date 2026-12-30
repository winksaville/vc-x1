//! The `config` subcommand group: `config current` prints config
//! files as they are written ([`current`]), `config default` a config
//! with every key at its default, `config merge` a config's values over
//! those defaults, `config show` all three for a three-way diff
//! ([`show`]), and `config check` checks a config against the schema
//! ([`crate::config_cmd::check`]).
//!
//! - Read-only. Each prints a whole file, so two of them compare with
//!   any diff tool, `meld <(vc config current) <(vc config
//!   merge)` showing what a config leaves at its default.
//! - `default` is `merge` with no current config ([`render_merged`]), so
//!   the two cannot drift apart, and a missing config merges to the
//!   defaults.
//! - `-s` says where, which configs, the same on every verb:
//!   `work`, `agent`, `both`, `user`, or `all`, or `w`, `a`, `b`, or `u`
//!   ([`parse_config_scope`]), each verb's own `config.<verb>.scope`
//!   when not given, the work config's unless a config says
//!   ([`configured_scope`]). `default` and `merge` print one file, so
//!   their scope names one config. `current` and `check` also take
//!   paths, and `merge` one.
//! - A config is one of the schema's homes, [`Home`]: a work repo's, an
//!   agent repo's, or the user config, a repo's written in markdown and
//!   the user config in TOML.

use std::collections::HashMap;
use std::path::{Path, PathBuf};

use std::process::ExitCode;

use clap::{Args, Subcommand, ValueHint};

use log::info;

use crate::common::{bot_repo_path, find_workspace_root};
use crate::config_md::{history_md, history_toml, ordered_keys, render_file, vc_config_path};
use crate::config_schema::{
    ConfigKey, Home, ValueKind, by_table, format_value, render_key_block, schema, section_and_leaf,
};
use crate::context::Context;
use crate::logging::VERBATIM;
use crate::options_flags::scope::{Scope, Side, parse_scope};
use crate::subcommand::SubcommandRunner;

pub mod check;
pub mod current;
pub mod output;

use output::{Doc, OutputArgs, write_docs};

/// Where a `config` verb looks: the repos' configs `-s` names and
/// whether the user config is among them.
#[derive(Clone, Debug, PartialEq)]
pub struct ConfigScope {
    pub repos: Scope,
    pub user: bool,
}

impl ConfigScope {
    /// The configs this scope names, in order: the repos' as given,
    /// then the user config.
    pub fn homes(&self) -> Vec<Home> {
        let mut homes: Vec<Home> = self
            .repos
            .0
            .iter()
            .map(|side| match side {
                Side::Work => Home::WorkspaceCode,
                Side::Bot => Home::WorkspaceBot,
            })
            .collect();
        if self.user {
            homes.push(Home::User);
        }
        homes
    }

    /// The one config this scope names, for a verb that prints one
    /// file, `verb` naming it in the error when the scope names more.
    pub fn one(&self, verb: &str) -> Result<Home, String> {
        match self.homes().as_slice() {
            [home] => Ok(*home),
            homes => Err(format!(
                "config {verb}: the scope names {} configs, and stdout holds one: give `work`, \
                 `agent`, or `user`, or `w`, `a`, or `u`, or `-o DIR` for a file each",
                homes.len()
            )),
        }
    }
}

/// Parse a `config` verb's `-s`: `work`, `agent`, `both`, `user`, or
/// `all`, or `w`, `a`, `b`, or `u`, `all` being both repos' configs and the
/// user config. The user config is in no repo, so `user` and `all` are
/// the `config` verbs' alone, every other command's `-s` naming repos.
pub fn parse_config_scope(s: &str) -> Result<ConfigScope, String> {
    match s {
        "user" | "u" => Ok(ConfigScope {
            repos: Scope(Vec::new()),
            user: true,
        }),
        "all" => Ok(ConfigScope {
            repos: Scope(vec![Side::Work, Side::Bot]),
            user: true,
        }),
        other => parse_scope(other)
            .map(|repos| ConfigScope { repos, user: false })
            .map_err(|_| {
                format!(
                    "--scope: '{other}' is not a config scope. Expected one of `work`, `agent`, \
                     `both`, `user`, or `all`, or `w`, `a`, `b`, or `u`."
                )
            }),
    }
}

/// The form `config current -k` prints a file in.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Form {
    /// The file as it is written.
    Md,
    /// What a `.md` config's `toml` fences hold.
    Toml,
}

/// Parse a `-k` value: `md` or `toml`.
pub fn parse_form(s: &str) -> Result<Form, String> {
    match s {
        "md" => Ok(Form::Md),
        "toml" => Ok(Form::Toml),
        other => Err(format!(
            "--kind: '{other}' is not a form. Expected `md` or `toml`."
        )),
    }
}

/// The repos' configs a verb reads, or explicit config-file paths. The
/// user config is beside it ([`Target`]).
///
/// - `Scope`: the repos' sides, resolved against the surrounding
///   workspace, and empty when `-s user` names the user config alone.
/// - `Paths`: explicit config files, by path.
/// - `Default`: nothing given, the verb's configured scope
///   ([`configured_scope`]), resolved when the command runs, since
///   clap reads no config.
#[derive(Clone, Debug, PartialEq)]
pub enum ConfigTarget {
    Scope(Scope),
    Paths(Vec<PathBuf>),
    Default,
}

/// What `config current` and `config check` read: the repos' configs
/// or paths, and whether the user config is among them.
#[derive(Clone, Debug, PartialEq)]
pub struct Target {
    pub configs: ConfigTarget,
    pub user: bool,
}

impl Target {
    /// The target `-s` or the paths name, the paths when given, the
    /// configured default when neither. Clap keeps the two exclusive.
    pub fn of(scope: &Option<ConfigScope>, paths: &[PathBuf]) -> Self {
        match (scope, paths) {
            (_, [_, ..]) => Self {
                configs: ConfigTarget::Paths(paths.to_vec()),
                user: false,
            },
            (Some(scope), []) => Self::scoped(scope),
            (None, []) => Self {
                configs: ConfigTarget::Default,
                user: false,
            },
        }
    }

    /// The target `scope` names.
    fn scoped(scope: &ConfigScope) -> Self {
        Self {
            configs: ConfigTarget::Scope(scope.repos.clone()),
            user: scope.user,
        }
    }

    /// The target with `Default` made `verb`'s configured scope, every
    /// other target as it is.
    pub fn resolve(
        &self,
        verb: Verb,
        ctx: &Context,
        root: Option<&Path>,
    ) -> Result<Target, Box<dyn std::error::Error>> {
        match self.configs {
            ConfigTarget::Default => Ok(Self::scoped(&configured_scope(verb, ctx, root)?)),
            _ => Ok(self.clone()),
        }
    }
}

/// The `config` verb a default scope is for, each with its own key.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Verb {
    Current,
    Default,
    Merge,
    Show,
    Check,
}

impl Verb {
    /// The verb's name on the command line.
    pub fn name(self) -> &'static str {
        match self {
            Verb::Current => "current",
            Verb::Default => "default",
            Verb::Merge => "merge",
            Verb::Show => "show",
            Verb::Check => "check",
        }
    }

    /// The key holding this verb's default scope.
    pub fn key(self) -> &'static str {
        match self {
            Verb::Current => "config.current.scope",
            Verb::Default => "config.default.scope",
            Verb::Merge => "config.merge.scope",
            Verb::Show => "config.show.scope",
            Verb::Check => "config.check.scope",
        }
    }

    /// This verb's value in the user config.
    fn user_value(self, ctx: &Context) -> Option<&String> {
        match self {
            Verb::Current => ctx.user_config.config_current_scope.as_ref(),
            Verb::Default => ctx.user_config.config_default_scope.as_ref(),
            Verb::Merge => ctx.user_config.config_merge_scope.as_ref(),
            Verb::Show => ctx.user_config.config_show_scope.as_ref(),
            Verb::Check => ctx.user_config.config_check_scope.as_ref(),
        }
    }
}

/// The scope `verb` takes without `-s` or a path: its key,
/// `config.<verb>.scope`, in the workspace's work config, else in the
/// user config, else the work config's. A value that is no config
/// scope is an error naming the key and the config it is in.
///
/// A workspace config that cannot be read is passed over, since
/// `config check` is what reports it, and must still run.
pub fn configured_scope(
    verb: Verb,
    ctx: &Context,
    root: Option<&Path>,
) -> Result<ConfigScope, Box<dyn std::error::Error>> {
    let key = verb.key();
    let workspace = root
        .and_then(|r| crate::config_md::load(r).ok().flatten())
        .and_then(|c| crate::toml_simple::toml_get(&c.map, key).cloned());
    let (value, from) = match (workspace, verb.user_value(ctx)) {
        (Some(v), _) => (v, "the workspace config"),
        (None, Some(v)) => (v.clone(), "the user config"),
        (None, None) => {
            return Ok(ConfigScope {
                repos: Scope(vec![Side::Work]),
                user: false,
            });
        }
    };
    parse_config_scope(&value).map_err(|e| format!("{key} in {from}: {e}").into())
}

/// How a written config shows a key it does not set: `Active`, set to
/// its default, so the file owns every value and a new vc-x1's default
/// reaches it only when taken, or `Passive`, commented at its default,
/// so it follows vc-x1's.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Defaults {
    Active,
    Passive,
}

/// Parse a `--defaults` or `config.defaults` value: `active` or
/// `passive`.
pub fn parse_defaults(s: &str) -> Result<Defaults, String> {
    match s {
        "active" => Ok(Defaults::Active),
        "passive" => Ok(Defaults::Passive),
        other => Err(format!(
            "--defaults: '{other}' is not a mode. Expected `active` or `passive`."
        )),
    }
}

/// The `--defaults` flag, on each verb that writes a config.
#[derive(Args, Debug, Clone, Copy, Default, PartialEq)]
pub struct DefaultsArg {
    /// How a key the config does not set is written: `active`, set to
    /// its default, or `passive`, commented at it [default:
    /// config.defaults, else active]
    #[arg(long, value_name = "MODE", value_parser = parse_defaults)]
    pub defaults: Option<Defaults>,
}

/// The mode a written config takes: `flag` when given, else
/// `config.defaults` in the workspace's work config, else in the user
/// config, else `Active`. A value that is no mode is an error naming
/// the key and the config it is in.
pub fn resolve_defaults(
    flag: Option<Defaults>,
    ctx: &Context,
    root: Option<&Path>,
) -> Result<Defaults, Box<dyn std::error::Error>> {
    if let Some(mode) = flag {
        return Ok(mode);
    }
    const KEY: &str = "config.defaults";
    let workspace = root
        .and_then(|r| crate::config_md::load(r).ok().flatten())
        .and_then(|c| crate::toml_simple::toml_get(&c.map, KEY).cloned());
    let (value, from) = match (workspace, ctx.user_config.config_defaults.as_ref()) {
        (Some(v), _) => (v, "the workspace config"),
        (None, Some(v)) => (v.clone(), "the user config"),
        (None, None) => return Ok(Defaults::Active),
    };
    parse_defaults(&value).map_err(|e| format!("{KEY} in {from}: {e}").into())
}

/// The `config` group: a noun and its verbs.
#[derive(Args, Debug)]
pub struct ConfigGroupArgs {
    #[command(subcommand)]
    pub command: ConfigCommand,
}

/// The `config` subcommands.
#[derive(Subcommand, Debug)]
pub enum ConfigCommand {
    /// Print config files as they are written
    #[command(long_about = "Print config files as they are written.\n\n\
        -s says which: work, agent, both, user, or all, or w, a, b, or u,\n\
        the work config by default or what config.current.scope says, or\n\
        give any number of paths. One file prints as it is; several\n\
        each print under a heading naming the file. -k toml prints what\n\
        a .md config's toml fences hold, every other line blank, so a\n\
        parse error's line number is the file's. -o writes a file in\n\
        place of stdout, and with several a directory of them, work.md,\n\
        agent.md, and user.toml, or a path's own name.")]
    Current(current::CurrentArgs),

    /// Print a config with every key at its default
    #[command(long_about = "Print a config with every key at its default.\n\n\
        Each key with a default is set to it, or with --defaults passive\n\
        commented at it, and one with none shows an example, commented. It is what `config merge` prints when the\n\
        config is absent. -s says which config: work, agent, or user, or\n\
        w, a, or u, the work config by default or what config.default.scope\n\
        says. A repo's config prints in markdown, the user config in TOML.\n\
        The config itself is not read. -o writes a file in place of stdout, and with\n\
        both or all a directory of them, work.md, agent.md, and user.toml.")]
    Default(DefaultArgs),

    /// Print a config's values over the defaults
    #[command(long_about = "Print a config's values over the defaults.\n\n\
        Every key the config may hold, each at the config's value when it\n\
        sets one, else at its default, set, or with --defaults passive\n\
        commented, following vc-x1's: `config default` with the config's\n\
        values on top, ready for a diff tool against `config current`,\n\
        `meld <(vc config current) <(vc config merge)`. A key the\n\
        config sets that it may not hold is kept, under a comment saying\n\
        so. -s says which config: work, agent, or user, or w, a, or u, the\n\
        work config by default or what config.merge.scope says. PATH\n\
        names the file to merge in place of the scope's own, -s then\n\
        saying which config it is. A config that does not exist merges\n\
        to the defaults. -o writes a file in place of stdout, and with\n\
        both or all a directory of them, work.md, agent.md, and user.toml,\n\
        so `meld` compares two directories whole.")]
    Merge(MergeArgs),

    /// Show a config as it is, merged, and at its defaults
    #[command(
        long_about = "Show a config as it is, merged, and at its defaults.\n\n\
        The three files `config current`, `config merge`, and `config\n\
        default` print, in that order, the merge between the two it is\n\
        made of. Alone each prints under a heading; -o DIR writes them,\n\
        work.current.md, work.merge.md, and work.default.md, for a\n\
        three-way diff, `meld DIR/work.current.md DIR/work.merge.md\n\
        DIR/work.default.md`, the middle being the file to edit into the\n\
        new config. A config with no file has no current. --defaults says\n\
        how merge and default show a key the config does not set. -s says which:\n\
        work, agent, both, user, or all, or w, a, b, or u, the work config\n\
        by default or what config.show.scope says."
    )]
    Show(ShowArgs),

    /// Check config files
    #[command(long_about = "Check config files.\n\n\
        -s says which: work, agent, both, user, or all, or w, a, b, or u,\n\
        the work config by default or what config.check.scope says, or\n\
        give any number of paths. Verifies every key is one the schema\n\
        declares for that config, set once and of its kind, a key or table\n\
        in an older form is named with its current one, the file's own links\n\
        resolve, a side's config carries `repos.work-dir`, `clone` would find\n\
        the agent repo, and with agent, both, or all a dual workspace's two\n\
        [repos] registries agree. Read-only;\n\
        exits non-zero when anything is found.")]
    Check(crate::config_cmd::check::CheckConfigArgs),
}

impl ConfigGroupArgs {
    /// Run the `config` verb named.
    pub fn dispatch(&self, ctx: &mut Context) -> ExitCode {
        match &self.command {
            ConfigCommand::Current(args) => args.dispatch(ctx),
            ConfigCommand::Default(args) => args.dispatch(ctx),
            ConfigCommand::Merge(args) => args.dispatch(ctx),
            ConfigCommand::Show(args) => args.dispatch(ctx),
            ConfigCommand::Check(args) => args.dispatch(ctx),
        }
    }
}

/// `config default`'s arguments: `-s` for which configs, and `-o`.
#[derive(Args, Debug)]
pub struct DefaultArgs {
    /// Which config: `work`, `agent`, or `user`, or `w`, `a`, or `u`, and
    /// with `-o` `both` or `all` [default: config.default.scope, else
    /// work]
    #[arg(short = 's', long, value_name = "SCOPE", value_parser = parse_config_scope)]
    pub scope: Option<ConfigScope>,

    #[command(flatten)]
    pub defaults: DefaultsArg,

    #[command(flatten)]
    pub output: OutputArgs,
}

/// `config merge`'s arguments: `-s` for which config, and the file to
/// merge in place of its own.
#[derive(Args, Debug)]
pub struct MergeArgs {
    /// Which config: `work`, `agent`, or `user`, or `w`, `a`, or `u`, and
    /// with `-o` `both` or `all` [default: config.merge.scope, else
    /// work]
    #[arg(short = 's', long, value_name = "SCOPE", value_parser = parse_config_scope)]
    pub scope: Option<ConfigScope>,

    /// The config file to merge, in place of the scope's own
    #[arg(value_name = "PATH", value_hint = ValueHint::FilePath)]
    pub path: Option<PathBuf>,

    #[command(flatten)]
    pub defaults: DefaultsArg,

    #[command(flatten)]
    pub output: OutputArgs,
}

/// `config show`'s arguments: `-s` for which configs, and `-o`.
#[derive(Args, Debug)]
pub struct ShowArgs {
    /// Which configs: `work`, `agent`, `both`, `user`, or `all`, or
    /// `w`, `a`, `b`, or `u` [default: config.show.scope, else work]
    #[arg(short = 's', long, value_name = "SCOPE", value_parser = parse_config_scope)]
    pub scope: Option<ConfigScope>,

    #[command(flatten)]
    pub defaults: DefaultsArg,

    #[command(flatten)]
    pub output: OutputArgs,
}

impl SubcommandRunner for ShowArgs {
    type Params = PrintParams;

    /// Take the scope as given.
    fn to_params(&self) -> Result<Self::Params, String> {
        Ok(PrintParams {
            verb: Verb::Show,
            scope: self.scope.clone(),
            path: None,
            defaults: self.defaults.defaults,
            output: self.output.clone(),
        })
    }

    /// Run the `config show` op.
    fn run(ctx: &mut Context, params: &Self::Params) -> Result<(), Box<dyn std::error::Error>> {
        show(ctx, params)
    }
}

/// Inputs to the `config default` and `config merge` ops, flat, owned,
/// clap-free: the verb, the scope `-s` names, `None` for the
/// configured one, and the file `merge` names.
pub struct PrintParams {
    pub verb: Verb,
    pub scope: Option<ConfigScope>,
    pub path: Option<PathBuf>,
    pub defaults: Option<Defaults>,
    pub output: OutputArgs,
}

impl SubcommandRunner for DefaultArgs {
    type Params = PrintParams;

    /// Take the scope as given.
    fn to_params(&self) -> Result<Self::Params, String> {
        Ok(PrintParams {
            verb: Verb::Default,
            scope: self.scope.clone(),
            path: None,
            defaults: self.defaults.defaults,
            output: self.output.clone(),
        })
    }

    /// Run the `config default` op.
    fn run(ctx: &mut Context, params: &Self::Params) -> Result<(), Box<dyn std::error::Error>> {
        print_config(ctx, params)
    }
}

impl SubcommandRunner for MergeArgs {
    type Params = PrintParams;

    /// Take the scope and path as given.
    fn to_params(&self) -> Result<Self::Params, String> {
        Ok(PrintParams {
            verb: Verb::Merge,
            scope: self.scope.clone(),
            path: self.path.clone(),
            defaults: self.defaults.defaults,
            output: self.output.clone(),
        })
    }

    /// Run the `config merge` op.
    fn run(ctx: &mut Context, params: &Self::Params) -> Result<(), Box<dyn std::error::Error>> {
        print_config(ctx, params)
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
/// validates against the whole schema, no guessing.
pub(crate) fn in_any(_homes: &[Home]) -> bool {
    true
}

/// A key is settable in the user config if its homes include
/// `Home::User`.
pub(crate) fn in_user(homes: &[Home]) -> bool {
    homes.contains(&Home::User)
}

/// What `home`'s config is called in a file's lead.
fn config_name(home: Home) -> &'static str {
    match home {
        Home::WorkspaceCode => "a work repo's `.vc-config.md`",
        Home::WorkspaceBot => "an agent repo's `.vc-config.md`",
        Home::User => "the user config, `~/.config/vc/config.toml`",
    }
}

/// The comment over a key a config sets that it may not hold, which a
/// merge keeps rather than drop the config's data.
const NOT_HELD: &str = "# not one of this config's keys";

/// What opens the user config `default` and `merge` print, under the
/// line saying what it is.
const TOML_INTRO: &str = "\
#
# Each key is shown with its doc over its line. A key set is this file's own value, and a key
# commented out takes vc-x1's default, or is unset when it shows an example. config.defaults
# says how vc-x1 writes a key this file does not set: active, set to its default, or passive,
# commented. `vc config check -s user` checks the file's keys against the schema.

";

/// The file `home`'s config is in, `None` when it has none: the work
/// config at the workspace root, the agent config in the agent repo,
/// and the user config. A repo's config outside a workspace is an
/// error, since there is no repo to find it in.
fn home_file(home: Home) -> Result<Option<PathBuf>, Box<dyn std::error::Error>> {
    if home == Home::User {
        let path = crate::config::config_path()?;
        return Ok(path.exists().then_some(path));
    }
    let root = find_workspace_root()
        .ok_or("config merge: not inside a workspace, so `-s` names no file: give a path")?;
    let dir = match home {
        Home::WorkspaceBot => match bot_repo_path(&root)? {
            Some(dir) => dir,
            None => return Ok(None),
        },
        _ => root,
    };
    Ok(vc_config_path(&dir)?)
}

/// A key a config sets beside the schema's own for it: a dynamic key's
/// instance, `repo.category.rust` of `repo.category.<cat>`, with that
/// key's kind, or a key the config may not hold, with none.
struct Extra {
    path: String,
    value: String,
    kind: Option<ValueKind>,
}

impl Extra {
    /// The extra's assignment line, a key the config may not hold
    /// under [`NOT_HELD`], its value written as TOML: by its kind, or,
    /// for a key the schema gives none, a bool, number, or array as it
    /// is and anything else quoted.
    fn line(&self) -> String {
        let (_table, leaf) = section_and_leaf(&self.path);
        let raw = self.value.as_str();
        let value = match self.kind {
            Some(kind) => format_value(kind, raw),
            None if raw == "true" || raw == "false" || raw.starts_with('[') => raw.to_string(),
            None if raw.parse::<f64>().is_ok() => raw.to_string(),
            None => format!("{raw:?}"),
        };
        match self.kind {
            Some(_) => format!("{leaf} = {value}\n"),
            None => format!("{NOT_HELD}\n{leaf} = {value}\n"),
        }
    }

    /// The table the extra is in.
    fn table(&self) -> &str {
        section_and_leaf(&self.path).0
    }
}

/// The keys of `current` that are not one of `home`'s keys by path,
/// in path order: a dynamic key's instances, and keys `home`'s config
/// may not hold.
fn extras(home: Home, current: &HashMap<String, String>) -> Vec<Extra> {
    let mut extras: Vec<Extra> = current
        .iter()
        .filter(|(path, _)| {
            !schema()
                .iter()
                .any(|k| !k.dynamic && k.path == *path && k.homes.contains(&home))
        })
        .map(|(path, value)| Extra {
            path: path.clone(),
            value: value.clone(),
            kind: schema()
                .iter()
                .find(|k| k.dynamic && k.homes.contains(&home) && instance_of(k.path, path))
                .map(|k| k.kind),
        })
        .collect();
    extras.sort_by(|a, b| a.path.cmp(&b.path));
    extras
}

/// Whether `path` is an instance of the dynamic `pattern`: as many
/// segments, each equal or matched by a `<placeholder>`.
fn instance_of(pattern: &str, path: &str) -> bool {
    let pattern: Vec<&str> = pattern.split('.').collect();
    let path: Vec<&str> = path.split('.').collect();
    pattern.len() == path.len()
        && pattern
            .iter()
            .zip(&path)
            .all(|(p, a)| p == a || (p.starts_with('<') && p.ends_with('>')))
}

/// `home`'s config with every key at `current`'s value when it sets
/// one, else at its default, in the config's own form: a repo's in
/// markdown, the user config in TOML. `current` `None` is `config
/// default`, the config absent, so `default` is a merge over nothing.
/// `lead` says, in the file's third line, what the file is. A key
/// `current` does not set is set to its default when `defaults` is
/// `Active`, and commented at it when `Passive`. The lowest `vc` that
/// reads the file is always set, to this one's format
/// ([`crate::min_version::FORMAT`]).
///
/// A key `current` sets that is not one of the config's by path is
/// kept in its table, after the schema's keys, a dynamic key's instance
/// as it is and any other under [`NOT_HELD`], a table the schema has
/// not added after the rest, so the file says it once. The history
/// ends the file.
pub fn render_merged<'c>(
    home: Home,
    current: Option<&'c HashMap<String, String>>,
    lead: &str,
    defaults: Defaults,
) -> String {
    let value = |path: &str| -> Option<&'c str> {
        // What is written is in this vc-x1's format, whatever was read.
        if path == crate::min_version::KEY {
            return Some(crate::min_version::FORMAT);
        }
        current
            .and_then(|c| c.get(path).map(String::as_str))
            .or_else(|| match defaults {
                Defaults::Active => schema().iter().find(|k| k.path == path)?.default,
                Defaults::Passive => None,
            })
    };
    let extras = current.map(|c| extras(home, c)).unwrap_or_default();
    let keys: Vec<&ConfigKey> = ordered_keys()
        .into_iter()
        .filter(|k| k.homes.contains(&home))
        .collect();
    let mut out = match home {
        Home::User => {
            let mut out = format!("# vc-x1 user config\n#\n# {lead}\n{TOML_INTRO}");
            for (table, keys) in by_table(keys.into_iter()) {
                // A `<placeholder>` is no TOML key, so its table's
                // header is commented, as its keys are.
                let comment = if table.contains('<') { "# " } else { "" };
                out.push_str(&format!("{comment}[{table}]\n"));
                out.extend(keys.into_iter().map(|k| render_key_block(k, value(k.path))));
                out.extend(
                    extras
                        .iter()
                        .filter(|e| e.table() == table)
                        .map(|e| e.line() + "\n"),
                );
            }
            out
        }
        _ => {
            let mut out = render_file(lead, |homes| homes.contains(&home), value);
            for table in tables_of(&extras) {
                let lines: String = extras
                    .iter()
                    .filter(|e| e.table() == table)
                    .map(Extra::line)
                    .collect();
                let open = format!("```toml\n[{table}]\n");
                if let Some(at) = out.find(&open)
                    && let Some(close) = out[at..].find("\n```\n")
                {
                    out.insert_str(at + close + 1, &lines);
                }
            }
            out
        }
    };
    // A table the schema has not, after the rest, in the file's form.
    let known: Vec<&str> = schema()
        .iter()
        .filter(|k| k.homes.contains(&home))
        .map(|k| section_and_leaf(k.path).0)
        .collect();
    for table in tables_of(&extras) {
        if known.contains(&table) {
            continue;
        }
        let lines: String = extras
            .iter()
            .filter(|e| e.table() == table)
            .map(Extra::line)
            .collect();
        let header = if table.is_empty() {
            String::new()
        } else {
            format!("[{table}]\n")
        };
        let block = match home {
            Home::User => format!("{header}{lines}\n"),
            _ => format!(
                "\n## {}\n\nKeys this config sets that it may not hold.\n\n```toml\n\
                 {header}{lines}```\n",
                if table.is_empty() {
                    "(no table)".to_string()
                } else {
                    format!("[{table}]")
                }
            ),
        };
        // A key in no table is TOML's before every table header.
        let first_table = match home {
            Home::User => out.find("\n[").map(|at| at + 1),
            _ => out.find("\n## ["),
        };
        match first_table {
            Some(at) if table.is_empty() => out.insert_str(at, &block),
            _ => out.push_str(&block),
        }
    }
    out.push_str(&match home {
        Home::User => history_toml(),
        _ => history_md(),
    });
    out
}

/// The tables `extras` are in, each once, in order.
fn tables_of(extras: &[Extra]) -> Vec<&str> {
    let mut tables: Vec<&str> = Vec::new();
    for e in extras {
        if !tables.contains(&e.table()) {
            tables.push(e.table());
        }
    }
    tables
}

/// Print what `config default` or `config merge` was asked for: the
/// config the scope names, or the configured one, at its defaults, or
/// with its file's values over them, the file `merge`'s path or the
/// config's own. With `-o` each config the scope names is a file
/// ([`write_docs`]), and without it the scope names one, for stdout.
pub fn print_config(ctx: &Context, params: &PrintParams) -> Result<(), Box<dyn std::error::Error>> {
    let verb = params.verb.name();
    let scope = match &params.scope {
        Some(scope) => scope.clone(),
        None => configured_scope(params.verb, ctx, find_workspace_root().as_deref())?,
    };
    let defaults = resolve_defaults(params.defaults, ctx, find_workspace_root().as_deref())?;
    let homes = match params.output.output {
        Some(_) => scope.homes(),
        None => vec![scope.one(verb)?],
    };
    if params.path.is_some() && homes.len() > 1 {
        return Err(format!(
            "config {verb}: a path is one config's file, and the scope names {}: give `work`, \
             `agent`, or `user`, or `w`, `a`, or `u`",
            homes.len()
        )
        .into());
    }
    let mut docs = Vec::new();
    for home in homes {
        docs.push(render_home(params, home, defaults)?);
    }
    match params.output.output {
        Some(_) => write_docs(verb, &params.output, &docs),
        None => {
            for doc in &docs {
                for line in doc.text.lines() {
                    info!(target: VERBATIM, "{line}");
                }
            }
            Ok(())
        }
    }
}

/// `home`'s config as `params.verb` prints it, named for `-o`: at its
/// defaults, or, for `merge`, the file's values over them.
fn render_home(
    params: &PrintParams,
    home: Home,
    defaults: Defaults,
) -> Result<Doc, Box<dyn std::error::Error>> {
    let path = match (params.verb, &params.path) {
        (Verb::Merge, Some(path)) => Some(path.clone()),
        (Verb::Merge, None) => home_file(home)?,
        _ => None,
    };
    let doc = render_over(home, path.as_deref(), defaults)?;
    Ok(Doc {
        file_name: format!("{}.{}", side_name(home), native_ext(home)),
        ..doc
    })
}

/// `home`'s config with `path`'s values over the defaults, or at the
/// defaults when there is no file, named `<side>.merge.<ext>` or
/// `<side>.default.<ext>`, as `config show` writes it.
fn render_over(
    home: Home,
    path: Option<&Path>,
    defaults: Defaults,
) -> Result<Doc, Box<dyn std::error::Error>> {
    let name = config_name(home);
    let (what, text) = match path {
        Some(path) => {
            let current =
                crate::config_md::load_file(path).map_err(|e| format!("config merge: {e}"))?;
            let about = format!(
                "The keys {name} may hold, `{}`'s values over the defaults",
                path.display()
            );
            let lead = with_version(&about, defaults);
            (
                "merge",
                render_merged(home, Some(&current), &lead, defaults),
            )
        }
        None => {
            let lead = with_version(&default_about(home), defaults);
            ("default", render_merged(home, None, &lead, defaults))
        }
    };
    Ok(Doc {
        file_name: format!("{}.{what}.{}", side_name(home), native_ext(home)),
        text,
        source: path.map(Path::to_path_buf),
    })
}

/// What a config is called in a file's name and a heading.
fn side_name(home: Home) -> &'static str {
    match home {
        Home::WorkspaceCode => "work",
        Home::WorkspaceBot => "agent",
        Home::User => "user",
    }
}

/// The extension of the form `default` and `merge` write `home`'s
/// config in.
fn native_ext(home: Home) -> &'static str {
    match home {
        Home::User => "toml",
        _ => "md",
    }
}

/// Show each config the scope names three ways, as it is, merged, and
/// at its defaults, in that order: under a heading each, or with `-o` a
/// file each, `<side>.current.<ext>`, `<side>.merge.<ext>`, and
/// `<side>.default.<ext>`. A config with no file has no current and is
/// merged over nothing.
pub fn show(ctx: &Context, params: &PrintParams) -> Result<(), Box<dyn std::error::Error>> {
    let scope = match &params.scope {
        Some(scope) => scope.clone(),
        None => configured_scope(Verb::Show, ctx, find_workspace_root().as_deref())?,
    };
    let defaults = resolve_defaults(params.defaults, ctx, find_workspace_root().as_deref())?;
    let mut docs = Vec::new();
    for home in scope.homes() {
        let side = side_name(home);
        let path = home_file(home)?;
        match &path {
            Some(path) => {
                let text = std::fs::read_to_string(path)
                    .map_err(|e| format!("config show: {}: {e}", path.display()))?;
                let ext = path.extension().map_or("".into(), |e| e.to_string_lossy());
                docs.push(Doc {
                    file_name: format!("{side}.current.{ext}"),
                    text,
                    source: Some(path.clone()),
                });
            }
            None => info!("{side} config: no file, so no current"),
        }
        let merged = render_over(home, path.as_deref(), defaults)?;
        if path.is_some() {
            docs.push(merged);
        }
        docs.push(render_over(home, None, defaults)?);
    }
    if params.output.output.is_some() {
        return write_docs("show", &params.output, &docs);
    }
    for (i, doc) in docs.iter().enumerate() {
        if i > 0 {
            info!(target: VERBATIM, "");
        }
        let heading = doc
            .file_name
            .rsplit_once('.')
            .map_or(&*doc.file_name, |(h, _)| h);
        info!(target: VERBATIM, "config show: {}", heading.replace('.', " "));
        for line in doc.text.lines() {
            info!(target: VERBATIM, "{line}");
        }
    }
    Ok(())
}

/// A lead's line: `about`, the mode, and the vc-x1 that wrote it.
fn with_version(about: &str, defaults: Defaults) -> String {
    let mode = match defaults {
        Defaults::Active => "active",
        Defaults::Passive => "passive",
    };
    format!(
        "{about}, defaults {mode}, from vc-x1 {}.",
        env!("CARGO_PKG_VERSION")
    )
}

/// What a config at its defaults says it is.
fn default_about(home: Home) -> String {
    format!(
        "The keys {} may hold, each at its default",
        config_name(home)
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Cli, Commands};
    use clap::Parser;

    /// The config command `args` parse to.
    fn parse(args: &[&str]) -> ConfigCommand {
        match Cli::try_parse_from(args).expect("parses").command {
            Some(Commands::Config(ConfigGroupArgs { command })) => command,
            _ => panic!("expected config"),
        }
    }

    /// The config scope is `-s`'s set and `user`, or `u`, and `all`,
    /// `all` being all three, and nothing else, `p` among it.
    #[test]
    fn a_config_scope_names_the_configs() {
        let homes = |s: &str| parse_config_scope(s).unwrap().homes();
        use Home::{User, WorkspaceBot as Agent, WorkspaceCode as Work};
        for (given, want) in [
            ("work", vec![Work]),
            ("w", vec![Work]),
            ("agent", vec![Agent]),
            ("a", vec![Agent]),
            ("both", vec![Work, Agent]),
            ("b", vec![Work, Agent]),
            ("user", vec![User]),
            ("u", vec![User]),
            ("all", vec![Work, Agent, User]),
        ] {
            assert_eq!(homes(given), want, "{given}");
        }
        for bad in ["p", "", "x", "U"] {
            let err = parse_config_scope(bad).unwrap_err();
            assert!(err.contains("`user`, or `all`"), "{bad}: {err}");
        }
        let ctx = Context::new(crate::config::UserConfig::default());
        for verb in [
            Verb::Current,
            Verb::Default,
            Verb::Merge,
            Verb::Show,
            Verb::Check,
        ] {
            assert_eq!(
                configured_scope(verb, &ctx, None).unwrap().homes(),
                vec![Work]
            );
        }
    }

    /// `default` and `merge` print one file, so their scope names one
    /// config, `both` and `all` refused naming the ones that do.
    #[test]
    fn a_one_file_verb_takes_one_config() {
        let one = |s: &str| parse_config_scope(s).unwrap().one("merge");
        assert_eq!(one("w"), Ok(Home::WorkspaceCode));
        assert_eq!(one("agent"), Ok(Home::WorkspaceBot));
        assert_eq!(one("user"), Ok(Home::User));
        for many in ["b", "all"] {
            let err = one(many).unwrap_err();
            assert!(err.starts_with("config merge: the scope names "), "{err}");
            assert!(err.contains("`work`, `agent`, or `user`"), "{err}");
        }
    }

    /// The verbs are `current`, `default`, `merge`, `show`, and `check`:
    /// `merge` takes `-s` and a path, and `default` and `show` `-s`
    /// alone.
    #[test]
    fn the_verbs_and_their_arguments() {
        match parse(&["vc", "config", "merge", "-s", "user", "x.toml"]) {
            ConfigCommand::Merge(a) => {
                assert_eq!(a.scope.unwrap().homes(), vec![Home::User]);
                assert_eq!(a.path, Some(PathBuf::from("x.toml")));
            }
            other => panic!("{other:?}"),
        }
        match parse(&["vc", "config", "default", "-s", "all", "-o", "d", "--force"]) {
            ConfigCommand::Default(a) => {
                assert_eq!(a.output.output, Some(PathBuf::from("d")));
                assert!(a.output.force);
            }
            other => panic!("{other:?}"),
        }
        match parse(&["vc", "config", "default", "-s", "a"]) {
            ConfigCommand::Default(a) => {
                assert_eq!(a.scope.unwrap().homes(), vec![Home::WorkspaceBot])
            }
            other => panic!("{other:?}"),
        }
        for args in [
            &["vc", "config", "default", "x.md"][..],
            &["vc", "config", "default", "-k", "toml"][..],
            &["vc", "config", "merge", "a.md", "b.md"][..],
            &["vc", "config", "merge", "--force"][..],
            &["vc", "config", "show", "x.md"][..],
        ] {
            assert!(Cli::try_parse_from(args).is_err(), "{args:?}");
        }
    }

    /// A bare `config` is clap's error, the group printing its help,
    /// which names the verbs.
    #[test]
    fn a_bare_config_is_an_error() {
        let e = Cli::try_parse_from(["vc", "config"]).unwrap_err();
        assert_eq!(
            e.kind(),
            clap::error::ErrorKind::DisplayHelpOnMissingArgumentOrSubcommand,
            "{e}"
        );
    }

    /// The keys a rendered config sets, a repo's through its fences,
    /// none set twice.
    fn keys_of(home: Home, text: &str) -> HashMap<String, String> {
        let toml = match home {
            Home::User => text.to_string(),
            _ => crate::md_fence::md_to_toml(text).expect("fences close"),
        };
        let (map, repeated) = crate::toml_simple::toml_parse_all(&toml);
        assert!(repeated.is_empty(), "{repeated:?}\n{text}");
        map
    }

    const HOMES: [Home; 3] = [Home::WorkspaceCode, Home::WorkspaceBot, Home::User];

    /// `default` is a merge over nothing: an empty config merges to the
    /// same file.
    #[test]
    fn default_is_a_merge_over_nothing() {
        let empty = HashMap::new();
        for home in HOMES {
            assert_eq!(
                render_merged(home, None, "x", Defaults::Active),
                render_merged(home, Some(&empty), "x", Defaults::Active),
                "{home:?}"
            );
        }
    }

    /// At its defaults a config sets every key it may hold that has a
    /// default, to it, and no other but the lowest `vc` that reads it, a
    /// key with none commented.
    #[test]
    fn default_sets_every_key_with_a_default() {
        for home in HOMES {
            let text = render_merged(home, None, "x", Defaults::Active);
            let set = keys_of(home, &text);
            let mut want = min_version();
            for key in schema().iter().filter(|k| k.homes.contains(&home)) {
                if let Some(default) = key.default {
                    want.insert(key.path.to_string(), default.to_string());
                }
            }
            assert_eq!(set, want, "{home:?}\n{text}");
        }
        let user = render_merged(Home::User, None, "x", Defaults::Active);
        assert!(user.starts_with("# vc-x1 user config\n#\n# x\n"), "{user}");
        // The history names `[repos]` in its prose, so the test is for a header.
        assert!(!user.lines().any(|l| l == "[repos]"), "{user}");
        let work = render_merged(Home::WorkspaceCode, None, "x", Defaults::Active);
        assert!(work.starts_with("# vc-x1 config file\n\nx\n"), "{work}");
        assert!(work.contains("\n# work-dir = \".\"\n"), "{work}");
    }

    /// The one key every written config sets, the lowest `vc` that reads
    /// it.
    fn min_version() -> HashMap<String, String> {
        map(&[(crate::min_version::KEY, crate::min_version::FORMAT)])
    }

    /// A merge writes this `vc`'s format, so it names that and not the
    /// older one the config has.
    #[test]
    fn a_merge_names_the_format_it_writes() {
        let current = map(&[(crate::min_version::KEY, "0.1.0")]);
        for home in HOMES {
            for defaults in [Defaults::Active, Defaults::Passive] {
                let text = render_merged(home, Some(&current), "x", defaults);
                let set = keys_of(home, &text);
                assert_eq!(
                    set.get(crate::min_version::KEY).map(String::as_str),
                    Some(crate::min_version::FORMAT),
                    "{home:?} {defaults:?}"
                );
            }
        }
    }

    /// The map `pairs` make.
    fn map(pairs: &[(&str, &str)]) -> HashMap<String, String> {
        pairs
            .iter()
            .map(|(k, v)| (k.to_string(), v.to_string()))
            .collect()
    }

    /// A merge sets the config's values over the defaults and keeps
    /// every key it sets, one it may not hold under a comment saying
    /// so, in its table, or a table of its own after the rest.
    #[test]
    fn merge_keeps_every_value_the_config_sets() {
        let current = map(&[
            ("repos.work-dir", "."),
            ("agent-session.col-width", "50"),
            ("agent-session.zzz", "1"),
            ("bogus.name", "x"),
            ("default.account", "me"),
        ]);
        let work = render_merged(Home::WorkspaceCode, Some(&current), "x", Defaults::Active);
        let set = keys_of(Home::WorkspaceCode, &work);
        for (path, value) in &current {
            assert_eq!(set.get(path), Some(value), "{path}\n{work}");
        }
        assert_eq!(
            set.get("agent-session.items").map(String::as_str),
            schema()
                .iter()
                .find(|k| k.path == "agent-session.items")
                .and_then(|k| k.default)
        );
        assert_eq!(work.matches(NOT_HELD).count(), 3, "{work}");
        assert!(work.contains("\n## [bogus]\n"), "{work}");
        assert!(
            work.contains(&format!("{NOT_HELD}\naccount = \"me\"\n")),
            "{work}"
        );

        let current = map(&[
            ("repo.category.rust", "rust-stuff"),
            ("default.zzz", "true"),
            ("top", "1"),
        ]);
        let user = render_merged(Home::User, Some(&current), "x", Defaults::Active);
        let set = keys_of(Home::User, &user);
        for (path, value) in &current {
            assert_eq!(set.get(path), Some(value), "{path}\n{user}");
        }
        assert_eq!(user.matches(NOT_HELD).count(), 2, "{user}");
        assert!(user.contains("\nrust = \"rust-stuff\"\n"), "{user}");
        assert!(user.contains("\n# [account.<name>.repo]\n"), "{user}");
        assert!(
            user.find("\ntop = 1\n") < user.find("\n[default]\n"),
            "a key in no table is before every table: {user}"
        );
    }

    /// Every config ends with the history, once, after a table the
    /// schema does not have, and the history sets no key.
    #[test]
    fn the_history_ends_every_config() {
        let last = crate::config_schema::HISTORY.lines().last().expect("text");
        let current = map(&[("bogus.name", "x")]);
        for home in HOMES {
            let text = render_merged(home, Some(&current), "x", Defaults::Passive);
            assert!(text.trim_end().ends_with(last), "{home:?}\n{text}");
            assert_eq!(text.matches(last).count(), 1, "{home:?}\n{text}");
            let mut want = current.clone();
            want.extend(min_version());
            assert_eq!(keys_of(home, &text), want, "{home:?}\n{text}");
        }
    }

    /// An extra's value is written by its kind, or as TOML would read
    /// it back when the schema gives it none.
    #[test]
    fn an_extras_value_reads_back() {
        let line = |value: &str| {
            Extra {
                path: "t.k".into(),
                value: value.into(),
                kind: None,
            }
            .line()
        };
        assert_eq!(line("true"), format!("{NOT_HELD}\nk = true\n"));
        assert_eq!(line("68"), format!("{NOT_HELD}\nk = 68\n"));
        assert_eq!(line("[\"a\"]"), format!("{NOT_HELD}\nk = [\"a\"]\n"));
        assert_eq!(line("a b"), format!("{NOT_HELD}\nk = \"a b\"\n"));
        assert!(instance_of("repo.category.<cat>", "repo.category.rust"));
        assert!(!instance_of("repo.category.<cat>", "repo.category"));
    }

    /// Passive defaults leave every key the config does not set
    /// commented but the lowest `vc`, and a key it sets set, so a passive merge differs
    /// from the file only where the schema does.
    #[test]
    fn passive_defaults_leave_unset_keys_commented() {
        for home in HOMES {
            let text = render_merged(home, None, "x", Defaults::Passive);
            assert_eq!(keys_of(home, &text), min_version(), "{home:?}\n{text}");
        }
        let current = map(&[("agent-session.col-width", "50")]);
        let work = render_merged(Home::WorkspaceCode, Some(&current), "x", Defaults::Passive);
        let mut want = current.clone();
        want.extend(min_version());
        assert_eq!(keys_of(Home::WorkspaceCode, &work), want, "{work}");
        assert!(work.contains("\n# items = \""), "{work}");
    }

    /// The mode is `--defaults`, else `config.defaults` in the user
    /// config, else active, a bad value an error naming the key.
    #[test]
    fn the_defaults_mode_resolves() {
        let mut cfg = crate::config::UserConfig::default();
        let ctx = Context::new(cfg.clone());
        assert_eq!(
            resolve_defaults(None, &ctx, None).unwrap(),
            Defaults::Active
        );
        assert_eq!(
            resolve_defaults(Some(Defaults::Passive), &ctx, None).unwrap(),
            Defaults::Passive
        );
        cfg.config_defaults = Some("passive".into());
        let ctx = Context::new(cfg.clone());
        assert_eq!(
            resolve_defaults(None, &ctx, None).unwrap(),
            Defaults::Passive
        );
        assert_eq!(
            resolve_defaults(Some(Defaults::Active), &ctx, None).unwrap(),
            Defaults::Active
        );
        cfg.config_defaults = Some("on".into());
        let err = resolve_defaults(None, &Context::new(cfg), None)
            .unwrap_err()
            .to_string();
        assert!(
            err.starts_with("config.defaults in the user config: "),
            "{err}"
        );
        assert!(Cli::try_parse_from(["vc", "config", "merge", "--defaults", "x"]).is_err());
        assert!(Cli::try_parse_from(["vc", "init", "x", "--defaults", "passive"]).is_ok());
    }
}
