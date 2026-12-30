//! The `symlink` subcommand, a noun and its verb, `create`: make the
//! `~/.claude/projects/<encoded-cwd>` symlink that points Claude
//! Code's per-project session directory at this workspace's
//! `.claude` repo.
//!
//! Also home to the shared `SymLink` planner (`new` / `with_meta`
//! / `create`), `encode_path`, and the `install` helper that
//! `vc init` / `clone` reuse for dual-scope runs.

use std::path::{Path, PathBuf};
use std::process::ExitCode;

use clap::{Args, Subcommand, ValueHint};
use log::{debug, info};

use crate::context::Context;
use crate::subcommand::SubcommandRunner;

/// What action the symlink operation needs to take.
#[derive(Debug, PartialEq, Eq)]
pub enum SymlinkAction {
    /// Nothing exists at the symlink path, create it.
    Create,
    /// An existing symlink points somewhere else, caller must decide whether to replace.
    Replace { current_target: PathBuf },
    /// The symlink already points to the correct target, nothing to do.
    AlreadyCorrect,
}

/// A planned symlink operation.
#[derive(Debug)]
pub struct SymLink {
    /// Absolute path to the target directory (what the symlink points to).
    pub abs_target: PathBuf,
    /// Full path of the symlink to create/replace.
    pub symlink_path: PathBuf,
    /// What action is needed.
    pub action: SymlinkAction,
}

/// Encode a path the way Claude Code does: every character that is
/// not an ASCII letter or digit becomes `-`.
///
/// - Claude Code's rule is `replace(/[^a-zA-Z0-9]/g, "-")`, which
///   runs over UTF-16 code units, so a character outside the Basic
///   Multilingual Plane becomes two dashes.
/// - Not reproduced: Claude Code cuts a name longer than 200
///   characters to 200 and appends a hash of the path.
/// - Source: the installed Claude Code binary, version 2.1.295,
///   read 2026-10-09.
pub fn encode_path(path: &str) -> String {
    let mut name = String::with_capacity(path.len());
    for c in path.chars() {
        if c.is_ascii_alphanumeric() {
            name.push(c);
        } else {
            (0..c.len_utf16()).for_each(|_| name.push('-'));
        }
    }
    name
}

/// Read what exists at a path without following symlinks.
///
/// Returns:
/// - `None`: nothing exists
/// - `Some(None)`: exists but is not a symlink
/// - `Some(Some(target))`: symlink pointing to target
fn probe(path: &Path) -> Option<Option<PathBuf>> {
    match path.symlink_metadata() {
        Err(_) => None,
        Ok(meta) => {
            if meta.is_symlink() {
                // OK: TOCTOU race after symlink_metadata, so an empty PathBuf forces recreate
                Some(Some(std::fs::read_link(path).unwrap_or_default()))
            } else {
                Some(None)
            }
        }
    }
}

impl SymLink {
    /// Plan a symlink operation by probing the filesystem.
    ///
    /// # Arguments
    /// * `cwd`: current working directory (used to derive the symlink name)
    /// * `target`: the directory the symlink should point to (resolved to absolute)
    /// * `symlink_dir`: parent directory for the symlink (e.g. `~/.claude/projects`)
    pub fn new(cwd: &Path, target: &Path, symlink_dir: &Path) -> Result<Self, String> {
        // Claude Code names a project by its real working directory,
        // which has no `.` or `..` in it, so the name is derived from
        // the same shape whatever the caller passed.
        let cwd = &crate::common::normalize_path(cwd);
        let abs_target = crate::common::normalize_path(&if target.is_absolute() {
            target.to_path_buf()
        } else {
            cwd.join(target)
        });

        let cwd_str = cwd
            .to_str()
            .ok_or_else(|| "current directory path is not valid UTF-8".to_string())?;
        let symlink_name = encode_path(cwd_str);
        let symlink_path = symlink_dir.join(symlink_name);

        let action = match probe(&symlink_path) {
            None => SymlinkAction::Create,
            Some(None) => {
                return Err(format!(
                    "'{}' exists and is not a symlink",
                    symlink_path.display()
                ));
            }
            Some(Some(current_target)) => {
                if current_target == abs_target {
                    SymlinkAction::AlreadyCorrect
                } else {
                    SymlinkAction::Replace { current_target }
                }
            }
        };

        Ok(SymLink {
            abs_target,
            symlink_path,
            action,
        })
    }

    /// Plan a symlink operation from pre-probed metadata (for testing).
    #[cfg(test)]
    pub fn with_meta(
        cwd: &Path,
        target: &Path,
        symlink_dir: &Path,
        symlink_meta: Option<Option<PathBuf>>,
    ) -> Result<Self, String> {
        // Claude Code names a project by its real working directory,
        // which has no `.` or `..` in it, so the name is derived from
        // the same shape whatever the caller passed.
        let cwd = &crate::common::normalize_path(cwd);
        let abs_target = crate::common::normalize_path(&if target.is_absolute() {
            target.to_path_buf()
        } else {
            cwd.join(target)
        });

        let cwd_str = cwd
            .to_str()
            .ok_or_else(|| "current directory path is not valid UTF-8".to_string())?;
        let symlink_name = encode_path(cwd_str);
        let symlink_path = symlink_dir.join(symlink_name);

        let action = match symlink_meta {
            None => SymlinkAction::Create,
            Some(None) => {
                return Err(format!(
                    "'{}' exists and is not a symlink",
                    symlink_path.display()
                ));
            }
            Some(Some(current_target)) => {
                if current_target == abs_target {
                    SymlinkAction::AlreadyCorrect
                } else {
                    SymlinkAction::Replace { current_target }
                }
            }
        };

        Ok(SymLink {
            abs_target,
            symlink_path,
            action,
        })
    }

    /// Execute the symlink operation: create the target dir if needed, create/replace the symlink.
    pub fn create(&self, create_target: bool) -> Result<(), String> {
        debug!(
            "symlink {} -> {}",
            self.symlink_path.display(),
            self.abs_target.display()
        );

        if create_target && !self.abs_target.exists() {
            std::fs::create_dir_all(&self.abs_target).map_err(|e| {
                format!("cannot create target '{}': {e}", self.abs_target.display())
            })?;
        }

        if let Some(parent) = self.symlink_path.parent() {
            std::fs::create_dir_all(parent).map_err(|e| {
                format!(
                    "cannot create symlink directory '{}': {e}",
                    parent.display()
                )
            })?;
        }

        match &self.action {
            SymlinkAction::Create => {}
            SymlinkAction::Replace { .. } => {
                std::fs::remove_file(&self.symlink_path).map_err(|e| {
                    format!(
                        "cannot remove existing symlink '{}': {e}",
                        self.symlink_path.display()
                    )
                })?;
            }
            SymlinkAction::AlreadyCorrect => return Ok(()),
        }

        #[cfg(unix)]
        std::os::unix::fs::symlink(&self.abs_target, &self.symlink_path).map_err(|e| {
            format!(
                "cannot create symlink '{}' -> '{}': {e}",
                self.symlink_path.display(),
                self.abs_target.display()
            )
        })?;

        #[cfg(not(unix))]
        return Err("symlink creation is only supported on Unix".to_string());

        Ok(())
    }
}

/// `~/.claude/projects/`: the standard Claude Code symlink
/// directory. Shared default for `install` and the
/// `vc symlink create` subcommand.
pub(crate) fn default_symlink_dir() -> Result<PathBuf, Box<dyn std::error::Error>> {
    let home =
        std::env::var("HOME").map_err(|_| "HOME environment variable not set".to_string())?;
    Ok(PathBuf::from(home).join(".claude").join("projects"))
}

/// Install the standard Claude Code workspace symlink for `project_dir`.
///
/// Links `~/.claude/projects/<encoded>` -> `<project_dir>/.claude`.
/// Silent: caller is expected to announce the action (if desired)
/// and to include the resulting `SymLink` in any final summary
/// output.
///
/// Shared by `vc clone --scope=work,bot` and `vc init
/// --scope=work,bot`. The full `vc symlink create` subcommand below
/// can't directly call `install`: it has different
/// responsibilities (`--target` / `--symlink-dir` overrides,
/// replace prompts, `--list`, and `sl.create(true)` vs `false`),
/// but both share `default_symlink_dir` for default-path
/// computation.
pub fn install(project_dir: &Path) -> Result<SymLink, Box<dyn std::error::Error>> {
    let sl = SymLink::new(
        project_dir,
        &default_bot_target(project_dir),
        &default_symlink_dir()?,
    )?;
    sl.create(false)?;
    Ok(sl)
}

/// Refuse a `project_dir` whose symlink path is taken by something
/// that is no symlink, before `init` makes anything, where
/// [`install`], init's last step, would refuse it after the push.
pub fn check(project_dir: &Path) -> Result<(), Box<dyn std::error::Error>> {
    Ok(check_in(project_dir, &default_symlink_dir()?)?)
}

/// [`check`] against the symlink directory `symlink_dir`.
///
/// Claude Code makes `<symlink_dir>/<encoded project_dir>` a real
/// directory, holding its transcripts, for a session started in
/// `project_dir` before the workspace is one. A symlink there,
/// whatever it points at, is [`install`]'s to keep or replace.
pub(crate) fn check_in(project_dir: &Path, symlink_dir: &Path) -> Result<(), String> {
    let cwd = crate::common::normalize_path(project_dir);
    let cwd_str = cwd
        .to_str()
        .ok_or_else(|| format!("'{}' is not valid UTF-8", cwd.display()))?;
    let path = symlink_dir.join(encode_path(cwd_str));
    match probe(&path) {
        Some(None) => Err(format!(
            "'{}' exists and is not a symlink: a Claude Code session started in the target made \
             it, and init links that path to the agent repo. Exit the session, move the \
             directory aside, and run init again",
            path.display()
        )),
        _ => Ok(()),
    }
}

/// Default symlink target: the workspace config's bot dir name,
/// falling back to `.claude` when no
/// config resolves (e.g. mid-init before both sides exist).
fn default_bot_target(project_dir: &Path) -> PathBuf {
    crate::common::configured_bot_dir(project_dir)
        .ok()
        .flatten()
        .and_then(|p| p.file_name().map(PathBuf::from))
        .unwrap_or_else(|| PathBuf::from(".claude"))
}

// -- Subcommand --

/// Act on the Claude Code project symlink.
#[derive(Args, Debug)]
pub struct SymlinkArgs {
    #[command(subcommand)]
    pub command: SymlinkCommand,
}

/// The `symlink` subcommands.
#[derive(Subcommand, Debug)]
pub enum SymlinkCommand {
    /// Create the Claude Code project symlink, or replace it
    Create(SymlinkCreateArgs),
}

impl SymlinkArgs {
    /// Run the `symlink` verb named.
    pub fn dispatch(&self, ctx: &mut Context) -> ExitCode {
        match &self.command {
            SymlinkCommand::Create(args) => args.dispatch(ctx),
        }
    }
}

#[derive(Args, Debug)]
pub struct SymlinkCreateArgs {
    /// Directory to link to [default: from repos.agent-dir, else .claude]
    #[arg(long, value_name = "PATH", value_hint = ValueHint::DirPath)]
    pub target: Option<String>,

    /// Directory for symlink [default: ~/.claude/projects]
    #[arg(long, value_name = "PATH")]
    pub symlink_dir: Option<PathBuf>,

    /// List contents of symlinked directory after creation
    #[arg(short, long)]
    pub list: bool,

    /// Replace existing symlink without prompting
    #[arg(short, long)]
    pub yes: bool,
}

/// Inputs to the symlink op, flat, owned, clap-free.
///
/// - `target`: the `TARGET` positional (None => `.claude`).
/// - `symlink_dir`: `--symlink-dir` override (None =>
///   `~/.claude/projects`).
/// - `list`: `-l` / `--list`, list the linked dir's contents
///   afterward.
/// - `yes`: `-y` / `--yes`, replace an existing symlink without
///   prompting.
pub struct SymlinkCreateParams {
    pub target: Option<String>,
    pub symlink_dir: Option<PathBuf>,
    pub list: bool,
    pub yes: bool,
}

impl From<&SymlinkCreateArgs> for SymlinkCreateParams {
    /// Convert clap-derived `SymlinkCreateArgs` into the flat
    /// `SymlinkCreateParams` (total: every field copies straight over).
    fn from(a: &SymlinkCreateArgs) -> Self {
        Self {
            target: a.target.clone(),
            symlink_dir: a.symlink_dir.clone(),
            list: a.list,
            yes: a.yes,
        }
    }
}

impl SubcommandRunner for SymlinkCreateArgs {
    type Params = SymlinkCreateParams;

    /// Delegate to the existing `From<&SymlinkCreateArgs>` impl above
    /// (total: never fails).
    fn to_params(&self) -> Result<Self::Params, String> {
        Ok(SymlinkCreateParams::from(self))
    }

    /// Run the `symlink_create` op.
    fn run(ctx: &mut Context, params: &Self::Params) -> Result<(), Box<dyn std::error::Error>> {
        symlink_create(ctx, params)
    }
}

/// Run the `symlink create` subcommand: create (or replace, with a
/// prompt unless `--yes`) the `~/.claude/projects/<encoded-cwd>`
/// symlink for the current directory.
///
/// `ctx` says whether there is a terminal to ask at.
pub fn symlink_create(
    ctx: &Context,
    params: &SymlinkCreateParams,
) -> Result<(), Box<dyn std::error::Error>> {
    debug!("symlink create: enter");
    let cwd = std::env::current_dir()?;

    let target = match &params.target {
        Some(t) => PathBuf::from(t),
        None => default_bot_target(&cwd),
    };

    let symlink_dir = match &params.symlink_dir {
        Some(d) => d.clone(),
        None => default_symlink_dir()?,
    };

    let sl = SymLink::new(&cwd, &target, &symlink_dir)?;

    // Handle interactive prompt for replacement
    if let SymlinkAction::Replace { ref current_target } = sl.action {
        info!(
            "Existing symlink: {} -> {}",
            sl.symlink_path.display(),
            current_target.display()
        );
        confirm(params.yes, ctx.stdin_is_tty)?;
    }

    if sl.action == SymlinkAction::AlreadyCorrect {
        info!(
            "Already correct: {} -> {}",
            sl.symlink_path.display(),
            sl.abs_target.display()
        );
    } else {
        sl.create(true)?;
        info!(
            "Created: {} -> {}",
            sl.symlink_path.display(),
            sl.abs_target.display()
        );
    }

    if params.list {
        let abs_target = if target.is_absolute() {
            target
        } else {
            cwd.join(&target)
        };
        info!("");
        info!("Contents of {}:", abs_target.display());
        for entry in std::fs::read_dir(&abs_target)? {
            let entry = entry?;
            info!("  {}", entry.file_name().to_string_lossy());
        }
    }

    debug!("symlink create: exit");
    Ok(())
}

/// Ask before replacing a symlink, unless `--yes`. With no terminal to
/// ask, or on a no, it is an error, and the symlink stays as it was.
fn confirm(yes: bool, stdin_is_tty: bool) -> Result<(), Box<dyn std::error::Error>> {
    if yes {
        return Ok(());
    }
    if !stdin_is_tty {
        return Err(
            "symlink create: replacing a symlink asks, and stdin is not a terminal, so nothing is \
             changed: --yes replaces it"
                .into(),
        );
    }
    let answer = crate::common::prompt("Replace with new target? [y/N] ")?;
    match answer.trim().to_ascii_lowercase().as_str() {
        "y" | "yes" => Ok(()),
        _ => Err("symlink create: declined, so nothing is changed".into()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// With no terminal the question is an error that names `--yes`, and
    /// `--yes` answers it.
    #[test]
    fn replacing_asks_and_yes_answers() {
        let err = confirm(false, false).unwrap_err().to_string();
        assert!(
            err.contains("--yes") && err.contains("nothing is changed"),
            "{err}"
        );
        confirm(true, false).expect("answered");
    }

    /// `symlink create` parses, and a bare `symlink`, which created one
    /// before 0.87.25, is refused, clap listing its verb.
    #[test]
    fn symlink_is_a_noun_and_its_verb() {
        use crate::Cli;
        use clap::Parser;
        use clap::error::ErrorKind;
        assert!(Cli::try_parse_from(["vc", "symlink", "create", "-y"]).is_ok());
        let bare = Cli::try_parse_from(["vc", "symlink"]).unwrap_err();
        assert_eq!(
            bare.kind(),
            ErrorKind::DisplayHelpOnMissingArgumentOrSubcommand
        );
    }

    #[test]
    fn encode_path_basic() {
        assert_eq!(
            encode_path("/home/wink/data/prgs/vc-x1"),
            "-home-wink-data-prgs-vc-x1"
        );
    }

    #[test]
    fn encode_path_with_dots() {
        assert_eq!(
            encode_path("/home/wink/.config/test"),
            "-home-wink--config-test"
        );
    }

    /// An underscore is a dash too, the name Claude Code already
    /// gave this project's directory.
    #[test]
    fn encode_path_with_underscore() {
        assert_eq!(
            encode_path("/home/wink/data/prgs/rust/io_uring-2-zcr-v4-x1"),
            "-home-wink-data-prgs-rust-io-uring-2-zcr-v4-x1"
        );
    }

    /// Every character that is not an ASCII letter or digit is a
    /// dash, one per UTF-16 code unit.
    #[test]
    fn encode_path_with_other_characters() {
        assert_eq!(encode_path("/a b+c@d~e"), "-a-b-c-d-e");
        assert_eq!(encode_path("/caf\u{e9}/X9"), "-caf--X9");
        assert_eq!(encode_path("/\u{1f600}"), "---");
    }

    /// A working directory with `.` or `..` in it names the symlink as
    /// its normalized form does, since that is the name Claude Code
    /// derives from the real directory.
    #[test]
    fn dotted_cwd_names_the_normalized_path() {
        let symlink_dir = Path::new("/home/user/.claude/projects");
        for cwd in ["/home/user/./project", "/home/user/x/../project"] {
            let sl = SymLink::with_meta(Path::new(cwd), Path::new(".claude"), symlink_dir, None)
                .unwrap();
            assert_eq!(
                sl.symlink_path,
                PathBuf::from("/home/user/.claude/projects/-home-user-project"),
                "{cwd}"
            );
            assert_eq!(
                sl.abs_target,
                PathBuf::from("/home/user/project/.claude"),
                "{cwd}"
            );
        }
    }

    #[test]
    fn new_create_when_nothing_exists() {
        let cwd = Path::new("/home/user/project");
        let target = Path::new(".claude");
        let symlink_dir = Path::new("/home/user/.claude/projects");

        let sl = SymLink::with_meta(cwd, target, symlink_dir, None).unwrap();

        assert_eq!(sl.abs_target, PathBuf::from("/home/user/project/.claude"));
        assert_eq!(
            sl.symlink_path,
            PathBuf::from("/home/user/.claude/projects/-home-user-project")
        );
        assert_eq!(sl.action, SymlinkAction::Create);
    }

    #[test]
    fn new_already_correct() {
        let cwd = Path::new("/home/user/project");
        let target = Path::new(".claude");
        let symlink_dir = Path::new("/home/user/.claude/projects");
        let current = PathBuf::from("/home/user/project/.claude");

        let sl = SymLink::with_meta(cwd, target, symlink_dir, Some(Some(current))).unwrap();
        assert_eq!(sl.action, SymlinkAction::AlreadyCorrect);
    }

    #[test]
    fn new_replace_different_target() {
        let cwd = Path::new("/home/user/project");
        let target = Path::new(".claude");
        let symlink_dir = Path::new("/home/user/.claude/projects");
        let current = PathBuf::from("/home/user/other/.claude");

        let sl = SymLink::with_meta(cwd, target, symlink_dir, Some(Some(current.clone()))).unwrap();
        assert_eq!(
            sl.action,
            SymlinkAction::Replace {
                current_target: current
            }
        );
    }

    #[test]
    fn new_error_not_a_symlink() {
        let cwd = Path::new("/home/user/project");
        let target = Path::new(".claude");
        let symlink_dir = Path::new("/home/user/.claude/projects");

        let err = SymLink::with_meta(cwd, target, symlink_dir, Some(None)).unwrap_err();
        assert!(err.contains("not a symlink"));
    }

    #[test]
    fn new_absolute_target() {
        let cwd = Path::new("/home/user/project");
        let target = Path::new("/tmp/my-claude");
        let symlink_dir = Path::new("/home/user/.claude/projects");

        let sl = SymLink::with_meta(cwd, target, symlink_dir, None).unwrap();
        assert_eq!(sl.abs_target, PathBuf::from("/tmp/my-claude"));
    }

    /// The path a session's real directory holds is refused, naming
    /// it once and what clears it, and a free path, or a symlink
    /// there, passes.
    #[cfg(unix)]
    #[test]
    fn check_refuses_a_real_directory_at_the_symlink_path() {
        let base = crate::test_helpers::unique_base("symlink-check");
        let projects = base.join("projects");
        let project = base.join("hello");
        let taken = projects.join(encode_path(project.to_str().unwrap()));
        std::fs::create_dir_all(&projects).unwrap();
        assert_eq!(check_in(&project, &projects), Ok(()));

        std::fs::create_dir_all(taken.join("memory")).unwrap();
        let err = check_in(&project, &projects).unwrap_err();
        assert!(
            err.starts_with(&format!(
                "'{}' exists and is not a symlink",
                taken.display()
            )),
            "{err}"
        );
        assert_eq!(
            err.matches(taken.to_str().unwrap()).count(),
            1,
            "the path is said once: {err}"
        );
        assert!(err.contains("move the directory aside"), "{err}");

        std::fs::remove_dir_all(&taken).unwrap();
        std::os::unix::fs::symlink(base.join("elsewhere"), &taken).unwrap();
        assert_eq!(check_in(&project, &projects), Ok(()));
        std::fs::remove_dir_all(&base).unwrap();
    }

    #[test]
    fn probe_nothing() {
        let path = Path::new("/nonexistent/path/that/does/not/exist");
        assert!(probe(path).is_none());
    }

    #[test]
    fn probe_regular_file() {
        let dir = std::env::temp_dir().join("symlink_test_probe_file");
        std::fs::create_dir_all(&dir).unwrap();
        let file = dir.join("regular");
        std::fs::write(&file, "hello").unwrap();

        let result = probe(&file);
        assert_eq!(result, Some(None)); // exists, not a symlink

        std::fs::remove_dir_all(&dir).ok();
    }

    #[cfg(unix)]
    #[test]
    fn probe_existing_symlink() {
        let dir = std::env::temp_dir().join("symlink_test_probe_link");
        std::fs::create_dir_all(&dir).unwrap();
        let target = dir.join("target_dir");
        std::fs::create_dir_all(&target).unwrap();
        let link = dir.join("the_link");
        std::os::unix::fs::symlink(&target, &link).unwrap();

        let result = probe(&link);
        assert_eq!(result, Some(Some(target.clone())));

        std::fs::remove_dir_all(&dir).ok();
    }

    #[cfg(unix)]
    #[test]
    fn create_symlink() {
        let dir = std::env::temp_dir().join("symlink_test_create");
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let target = dir.join("my_target");
        let symlink_path = dir.join("my_link");

        let sl = SymLink {
            abs_target: target.clone(),
            symlink_path: symlink_path.clone(),
            action: SymlinkAction::Create,
        };

        sl.create(true).unwrap();

        assert!(target.exists());
        assert!(symlink_path.symlink_metadata().unwrap().is_symlink());
        assert_eq!(std::fs::read_link(&symlink_path).unwrap(), target);

        std::fs::remove_dir_all(&dir).ok();
    }

    #[cfg(unix)]
    #[test]
    fn replace_symlink() {
        let dir = std::env::temp_dir().join("symlink_test_replace");
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let old_target = dir.join("old_target");
        std::fs::create_dir_all(&old_target).unwrap();
        let new_target = dir.join("new_target");
        std::fs::create_dir_all(&new_target).unwrap();
        let symlink_path = dir.join("the_link");
        std::os::unix::fs::symlink(&old_target, &symlink_path).unwrap();

        let sl = SymLink {
            abs_target: new_target.clone(),
            symlink_path: symlink_path.clone(),
            action: SymlinkAction::Replace {
                current_target: old_target,
            },
        };

        sl.create(false).unwrap();

        assert_eq!(std::fs::read_link(&symlink_path).unwrap(), new_target);

        std::fs::remove_dir_all(&dir).ok();
    }

    #[cfg(unix)]
    #[test]
    fn already_correct_is_noop() {
        let dir = std::env::temp_dir().join("symlink_test_noop");
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let target = dir.join("target");
        std::fs::create_dir_all(&target).unwrap();

        let sl = SymLink {
            abs_target: target,
            symlink_path: dir.join("nonexistent_link"),
            action: SymlinkAction::AlreadyCorrect,
        };

        sl.create(false).unwrap();
        assert!(!dir.join("nonexistent_link").exists());

        std::fs::remove_dir_all(&dir).ok();
    }
}
