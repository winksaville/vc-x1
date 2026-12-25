//! `vc-x1 repo delete`: remove a workspace from this machine.
//!
//! - The workspace is found by its `.vc-config.md`, as every command
//!   finds it: PATH is its root, or the current directory is inside
//!   it. A PATH that is not a root is refused, so a path given by
//!   hand never reaches a workspace above it.
//! - Its parts: the work-repo's directory, the agent-repo's when the
//!   config puts it outside the work-repo, and the Claude Code symlink
//!   `~/.claude/projects/<encoded root>` when it points at the
//!   agent-repo. A symlink pointing elsewhere, or a directory Claude
//!   Code made there, is left and named.
//! - `--local-remotes [DIR]` adds the bare repos the two `origin`s name
//!   when they are paths on this machine. A remote reached by a URL is
//!   never touched, and `--local-remotes` over one is refused. It
//!   chooses what is removed and accepts no loss.
//! - `--only-local-remotes [DIR]` removes those bare repos and nothing
//!   else, the workspace kept, its `origin`s then naming nothing.
//! - The remotes' directory is DIR, or without it the user config's
//!   `[default] local-remotes`, as `init --local-remotes [DIR]` reads
//!   it. An `origin` that is not in that directory is refused, so a
//!   bare repo somewhere unexpected is never removed, and so is a run
//!   that names no directory when the config sets none.
//! - A workspace already gone, PATH where it was, has no `origin` to
//!   read, so under either flag its remotes are found by name,
//!   `<name>.git` and `<name>.agent-session.git`, in that directory,
//!   both or neither ([`delete_gone`]).
//! - What removes the last copy of anything is refused: changes
//!   in the work `@`, commits no remote bookmark reaches, and,
//!   under `--local-remotes`, the remotes themselves, the pushed
//!   commits' other copy. `--force` accepts the loss, what is lost
//!   listed and confirmed, and a refusal it would lift ends with the
//!   command to run again. `--yes` answers the question and no
//!   refusal. The agent `@` holds the session's data and is listed,
//!   never refused.
//! - A dual workspace alone, `-s b` its one scope: `-s w`, `a`, and
//!   `p` are refused, as is a workspace with no agent repo
//!   ([`refuse_scope`](super::refuse_scope)).

use std::path::{Path, PathBuf};

use clap::{Args, ValueHint};
use log::{debug, info};

use crate::context::Context;
use crate::jj;
use crate::logging::VC;
use crate::options_flags::dry_run::DryRunFlag;
use crate::options_flags::scope::{RepoScope, repo_scope_parser};
use crate::subcommand::SubcommandRunner;

/// Remove a workspace from this machine.
#[derive(Args, Debug)]
pub struct DeleteArgs {
    /// The workspace's root [default: the workspace the current
    /// directory is in]
    #[arg(value_name = "PATH", value_hint = ValueHint::DirPath)]
    pub path: Option<PathBuf>,

    /// Also remove the bare repos the `origin`s are, when they are
    /// paths on this machine in DIR, never a remote reached by a URL,
    /// refused without `--force` [default DIR: the user config's
    /// `[default] local-remotes`]
    #[arg(
        long,
        value_name = "DIR",
        num_args = 0..=1,
        value_hint = ValueHint::DirPath,
    )]
    pub local_remotes: Option<Option<PathBuf>>,

    /// Remove the bare repos the `origin`s are, in DIR, and nothing
    /// else, the workspace kept, refused without `--force` [default
    /// DIR: the user config's `[default] local-remotes`]
    #[arg(
        long,
        value_name = "DIR",
        num_args = 0..=1,
        conflicts_with = "local_remotes",
        value_hint = ValueHint::DirPath,
    )]
    pub only_local_remotes: Option<Option<PathBuf>>,

    /// Delete although work is lost: changes in `@`, commits not pushed, and
    /// with `--local-remotes` the pushed commits' other copy
    #[arg(long)]
    pub force: bool,

    /// Remove without asking, for a run with no terminal, a refusal
    /// still refusing
    #[arg(long)]
    pub yes: bool,

    /// Hidden, `b` the one scope a repo command has: `-s b` is taken,
    /// and `w`, `a`, and `p` are refused with the reason
    /// ([`refuse_scope`](super::refuse_scope)).
    #[arg(
        short = 's',
        long,
        value_name = "SCOPE",
        hide = true,
        value_parser = repo_scope_parser(&["both", "work", "agent", "por"]),
    )]
    pub scope: Option<RepoScope>,

    /// Print what it would remove, and remove nothing
    #[command(flatten)]
    pub dry_run: DryRunFlag,
}

/// Inputs to the delete op, flat, owned, clap-free.
#[derive(Debug)]
pub struct DeleteParams {
    pub path: Option<PathBuf>,
    pub local_remotes: bool,
    pub only_local_remotes: bool,
    /// The DIR either remotes flag named.
    pub remotes_dir: Option<PathBuf>,
    pub force: bool,
    pub yes: bool,
    pub dry_run: bool,
}

impl From<&DeleteArgs> for DeleteParams {
    fn from(a: &DeleteArgs) -> Self {
        DeleteParams {
            path: a.path.clone(),
            local_remotes: a.local_remotes.is_some(),
            only_local_remotes: a.only_local_remotes.is_some(),
            remotes_dir: a
                .local_remotes
                .clone()
                .or_else(|| a.only_local_remotes.clone())
                .flatten(),
            force: a.force,
            yes: a.yes,
            dry_run: a.dry_run.value,
        }
    }
}

impl SubcommandRunner for DeleteArgs {
    type Params = DeleteParams;

    /// Refuse any `-s` but `b`, then convert.
    fn to_params(&self) -> Result<Self::Params, String> {
        super::refuse_scope("delete", self.scope.as_ref())?;
        Ok(DeleteParams::from(self))
    }

    /// Run the `delete` op.
    fn run(ctx: &mut Context, params: &Self::Params) -> Result<(), Box<dyn std::error::Error>> {
        debug!("repo delete: enter {params:?}");
        let cwd = std::env::current_dir()?;
        let projects = crate::symlink::default_symlink_dir()?;
        delete(ctx, params, &cwd, &projects)
    }
}

/// One repo's `origin`: a bare repo on this machine, a URL, or none.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Origin {
    /// No `origin`, as an `init` that failed before publishing leaves.
    None,
    /// A path on this machine that is a bare git repo.
    Local(PathBuf),
    /// A path on this machine that is not a bare git repo, never
    /// removed, so a config pointing at a working tree is safe.
    NotBare(PathBuf),
    /// A path on this machine where nothing is, as a run that removed
    /// it and stopped leaves.
    Gone(PathBuf),
    /// A URL, reached over the network, never touched.
    Url(String),
}

/// What is at the Claude Code symlink's path.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Link {
    /// Nothing.
    Absent,
    /// A symlink to the workspace's agent-repo, removed.
    Ours(PathBuf),
    /// A symlink pointing elsewhere, left.
    Elsewhere(PathBuf, PathBuf),
    /// Something that is not a symlink, Claude Code's own, left.
    NotSymlink(PathBuf),
}

/// One repo of the workspace and what it holds that is nowhere else.
#[derive(Debug, Clone)]
pub struct Repo {
    /// `work` or the agent-repo's directory name.
    pub label: String,
    /// The agent-repo, whose `@` is the session's data.
    pub agent: bool,
    pub path: PathBuf,
    /// Removed with its own directory, outside the work-repo.
    pub outside: bool,
    pub origin: Origin,
    /// The working copy holds changes.
    pub dirty_at: bool,
    /// Commits below `@` no remote bookmark reaches, short ids.
    pub unpushed: Vec<String>,
}

/// Everything `delete` found, before it removes anything.
#[derive(Debug, Clone)]
pub struct Plan {
    pub root: PathBuf,
    /// The work-repo first, then the agent-repo of a dual workspace.
    pub repos: Vec<Repo>,
    pub link: Link,
    pub local_remotes: bool,
    /// `--only-local-remotes`: the origins go and the workspace stays.
    pub only_remotes: bool,
    /// The directory the origins must be in under a remotes flag, the
    /// flag's DIR or the user config's default, and `None` when neither
    /// names one.
    pub remotes_dir: Option<PathBuf>,
    /// The flag's DIR as typed, for the command to run again.
    pub dir_arg: Option<PathBuf>,
    /// `--force`: the loss is accepted, so what is nowhere else is
    /// listed as lost in place of refusing.
    pub force: bool,
}

/// The workspace's root: PATH when it is one, else the workspace the
/// current directory is in. Refused when there is none, when PATH is
/// inside a workspace but not its root, and when the root holds the
/// home directory, since removing it would remove the home.
pub fn find_root(verb: &str, path: Option<&Path>, cwd: &Path) -> Result<PathBuf, String> {
    let root = match path {
        Some(p) => {
            let p = if p.is_absolute() {
                p.to_path_buf()
            } else {
                cwd.join(p)
            };
            let p = p
                .canonicalize()
                .map_err(|e| format!("repo {verb}: '{}' cannot be read: {e}", p.display()))?;
            match crate::common::find_workspace_root_from(&p) {
                Some(r) if r == p => r,
                Some(r) => {
                    return Err(format!(
                        "repo {verb}: '{}' is inside the workspace at '{}', not its root: name the \
                         root",
                        p.display(),
                        r.display()
                    ));
                }
                None => {
                    return Err(format!(
                        "repo {verb}: '{}' is no workspace, having no `.vc-config.md`",
                        p.display()
                    ));
                }
            }
        }
        None => crate::common::find_workspace_root_from(cwd).ok_or_else(|| {
            format!(
                "repo {verb}: '{}' is in no workspace, having no `.vc-config.md` above it: name \
                 the workspace's root",
                cwd.display()
            )
        })?,
    };
    if let Some(home) = crate::jj::session::home_dir()
        && let Ok(home) = home.canonicalize()
        && home.starts_with(&root)
    {
        return Err(format!(
            "repo {verb}: the workspace at '{}' holds the home directory '{}', and is left alone",
            root.display(),
            home.display()
        ));
    }
    Ok(root)
}

/// The local path an `origin` URL names, relative to `repo` when it
/// is relative, or `None` when it is a URL reached over the network.
pub fn local_path(url: &str, repo: &Path) -> Option<PathBuf> {
    let path = url.strip_prefix("file://").unwrap_or(url); // OK: no scheme, the URL is the path
    if path.starts_with('/') {
        Some(PathBuf::from(path))
    } else if path.starts_with("./") || path.starts_with("../") {
        Some(repo.join(path))
    } else {
        None
    }
}

/// Classify `repo`'s `origin`.
fn origin_of(repo: &Path) -> Result<Origin, Box<dyn std::error::Error>> {
    let Some(url) = jj::remote_url(repo, "origin")? else {
        return Ok(Origin::None);
    };
    let Some(path) = local_path(&url, repo) else {
        return Ok(Origin::Url(url));
    };
    if !path.exists() {
        return Ok(Origin::Gone(path));
    }
    let path = path.canonicalize().unwrap_or(path); // OK: unresolvable, it is named as written
    let bare = gix::open(&path).map(|r| r.is_bare()).unwrap_or(false); // OK: unreadable is not bare
    Ok(if bare {
        Origin::Local(path)
    } else {
        Origin::NotBare(path)
    })
}

/// Read one repo: its `origin`, its working copy, and the commits
/// below `@` no remote bookmark reaches. A directory already gone,
/// from a run that stopped, is planned as gone.
fn read_repo(
    label: &str,
    agent: bool,
    path: &Path,
    outside: bool,
) -> Result<Option<Repo>, Box<dyn std::error::Error>> {
    if !path.exists() {
        return Ok(None);
    }
    let origin = origin_of(path)?;
    let dirty_at = !jj::matches(path, "@ & empty()")?;
    let unpushed = jj::cids_short_of(
        path,
        "::visible_heads() ~ ::remote_bookmarks() ~ root() ~ @",
    )?;
    Ok(Some(Repo {
        label: label.to_string(),
        agent,
        path: path.to_path_buf(),
        outside,
        origin,
        dirty_at,
        unpushed,
    }))
}

/// What is at the symlink's path for the workspace at `root`, in the
/// directory `projects`, against the agent-repo `agent`.
pub fn link_of(root: &Path, agent: Option<&Path>, projects: &Path) -> Result<Link, String> {
    let name = crate::symlink::encode_path(
        root.to_str()
            .ok_or_else(|| format!("repo: '{}' is not valid UTF-8", root.display()))?,
    );
    let path = projects.join(name);
    let Ok(meta) = path.symlink_metadata() else {
        return Ok(Link::Absent);
    };
    if !meta.is_symlink() {
        return Ok(Link::NotSymlink(path));
    }
    let target = std::fs::read_link(&path)
        .map_err(|e| format!("repo: cannot read the symlink '{}': {e}", path.display()))?;
    let resolved = target.canonicalize().unwrap_or_else(|_| target.clone()); // OK: a dangling link compares as written
    let ours = agent.is_some_and(|a| a.canonicalize().map(|a| a == resolved).unwrap_or(false)); // OK: an agent-repo gone is not this link's
    Ok(if ours {
        Link::Ours(path)
    } else {
        Link::Elsewhere(path, target)
    })
}

/// A workspace's parts as found, before any verb acts on them.
#[derive(Debug, Clone)]
pub struct Survey {
    pub root: PathBuf,
    /// The work-repo first, then the agent-repo of a dual workspace.
    pub repos: Vec<Repo>,
    pub link: Link,
}

/// Find the workspace at `path`, or the one `cwd` is in, and read its
/// parts, changing nothing: the shared first step of `repo delete`,
/// `rename`, and `move`, `verb` naming the command in its messages.
/// A workspace with no agent repo is refused, a repo command writing a
/// dual workspace whole.
pub fn survey(
    verb: &str,
    path: Option<&Path>,
    cwd: &Path,
    projects: &Path,
) -> Result<Survey, Box<dyn std::error::Error>> {
    let root = find_root(verb, path, cwd)?;
    let agent = crate::common::configured_bot_dir(&root)?;
    if agent.is_none() {
        return Err(format!(
            "repo {verb}: the workspace at '{}' has no agent repo: a repo command writes a dual \
             workspace whole, and a plain repo is read by vc-x1, not written",
            root.display()
        )
        .into());
    }
    let mut repos: Vec<Repo> = read_repo("work", false, &root, false)?
        .into_iter()
        .collect();
    if let Some(agent) = &agent {
        let agent = agent.canonicalize().unwrap_or_else(|_| agent.clone()); // OK: a missing agent-repo is planned as gone
        if agent.starts_with(&root) && agent != root {
            repos.extend(read_repo(&label_of(&agent), true, &agent, false)?);
        } else if agent.starts_with(&root) || root.starts_with(&agent) {
            return Err(format!(
                "repo {verb}: the agent-repo '{}' and the work-repo '{}' hold each other, which no \
                 workspace vc-x1 makes does: nothing is changed",
                agent.display(),
                root.display()
            )
            .into());
        } else {
            repos.extend(read_repo(&label_of(&agent), true, &agent, true)?);
        }
    }
    let link = link_of(&root, agent.as_deref(), projects)?;
    Ok(Survey { root, repos, link })
}

/// Find the workspace and plan what `delete` removes, removing
/// nothing.
pub fn plan(
    params: &DeleteParams,
    cwd: &Path,
    projects: &Path,
) -> Result<Plan, Box<dyn std::error::Error>> {
    let Survey { root, repos, link } = survey("delete", params.path.as_deref(), cwd, projects)?;
    let remotes_dir = if params.local_remotes || params.only_local_remotes {
        remotes_dir(params, cwd)?
    } else {
        None
    };
    Ok(Plan {
        root,
        repos,
        link,
        local_remotes: params.local_remotes,
        only_remotes: params.only_local_remotes,
        remotes_dir,
        dir_arg: params.remotes_dir.clone(),
        force: params.force,
    })
}

/// The directory a remotes flag's remotes are in: the flag's DIR,
/// relative to `cwd` when relative, else the user config's `[default]
/// local-remotes`, and `None` when neither names one.
fn remotes_dir(
    params: &DeleteParams,
    cwd: &Path,
) -> Result<Option<PathBuf>, Box<dyn std::error::Error>> {
    let dir = match &params.remotes_dir {
        Some(d) => d.clone(),
        None => match crate::config::load()?.default_local_remotes {
            Some(d) => PathBuf::from(crate::init::expand_vars(&d)?),
            None => return Ok(None),
        },
    };
    let dir = if dir.is_absolute() {
        dir
    } else {
        cwd.join(dir)
    };
    Ok(Some(dir.canonicalize().unwrap_or(dir))) // OK: a directory not there is named as written
}

/// An agent-repo's label, its directory's name.
fn label_of(agent: &Path) -> String {
    agent
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_else(|| "agent".to_string()) // OK: a root path has no name
}

impl Plan {
    /// The flag that removes the origins, when one was given.
    fn remotes_flag(&self) -> Option<&'static str> {
        if self.only_remotes {
            Some("--only-local-remotes")
        } else if self.local_remotes {
            Some("--local-remotes")
        } else {
            None
        }
    }

    /// The URL remotes `--local-remotes` would have to leave, which
    /// refuse it.
    pub fn url_remotes(&self) -> Vec<String> {
        self.repos
            .iter()
            .filter_map(|r| match &r.origin {
                Origin::Url(u) => Some(format!("{} {u}", r.label)),
                _ => None,
            })
            .collect()
    }

    /// What is nowhere else, one line each: work in a working copy and
    /// commits no remote bookmark reaches. The agent `@` is the
    /// session's data and is a note of its own.
    pub fn nowhere_else(&self) -> Vec<String> {
        let mut out = Vec::new();
        for r in &self.repos {
            if r.dirty_at && !r.agent {
                out.push(format!("{}: @ has changes", r.label));
            }
            if !r.unpushed.is_empty() {
                out.push(format!(
                    "{}: {} commit(s) no remote bookmark reaches: {}",
                    r.label,
                    r.unpushed.len(),
                    r.unpushed.join(" ")
                ));
            }
        }
        out
    }

    /// Whether the agent `@` holds session data, which goes with it.
    pub fn agent_session(&self) -> bool {
        self.repos.iter().any(|r| r.agent && r.dirty_at)
    }

    /// The refusals `--force` does not lift, each under a remotes
    /// flag: a URL origin, which delete never touches, and a bare repo
    /// that is not in the remotes' directory, or with no directory
    /// named, so one somewhere unexpected is never removed.
    pub fn hard_refusals(&self) -> Vec<String> {
        let Some(flag) = self.remotes_flag() else {
            return Vec::new();
        };
        let mut out: Vec<String> = self
            .url_remotes()
            .iter()
            .map(|u| {
                format!(
                    "{flag}: the origin of {u} is a URL, which delete never touches: run without \
                     {flag}"
                )
            })
            .collect();
        for r in &self.repos {
            let Origin::Local(p) = &r.origin else {
                continue;
            };
            let Some(parent) = p.parent() else {
                continue;
            };
            match &self.remotes_dir {
                Some(dir) if dir == parent => {}
                Some(dir) => out.push(format!(
                    "{flag}: {}'s origin {} is not in '{}': name the directory it is in, `{flag} \
                     {}`",
                    r.label,
                    p.display(),
                    dir.display(),
                    parent.display()
                )),
                None => out.push(format!(
                    "{flag}: names no directory, and the user config sets no `[default] \
                     local-remotes`: {}'s origin is in '{}', so `{flag} {}`",
                    r.label,
                    parent.display(),
                    parent.display()
                )),
            }
        }
        out
    }

    /// The refusals `--force` lifts, each a loss: work that is nowhere
    /// else, when the workspace goes, and under either remotes flag the
    /// remotes themselves, a clean workspace's included. None under
    /// `--force`.
    pub fn loss_refusals(&self) -> Vec<String> {
        if self.force {
            return Vec::new();
        }
        let mut out: Vec<String> = Vec::new();
        if !self.only_remotes {
            out.extend(self.nowhere_else().iter().map(|w| {
                format!("{w}, and is nowhere else: push it, or --force deletes it anyway")
            }));
        }
        if let Some(flag) = self.remotes_flag() {
            out.push(format!(
                "{flag}: a remote is the pushed commits' other copy, so removing it takes --force"
            ));
        }
        out
    }

    /// The refusals, each a reason nothing is removed.
    pub fn refusals(&self) -> Vec<String> {
        let mut out = self.hard_refusals();
        out.extend(self.loss_refusals());
        out
    }

    /// The command that deletes anyway, when `--force` alone lifts
    /// every refusal, and `None` when one of them is not a loss or
    /// there is none.
    pub fn rerun(&self) -> Option<String> {
        if self.loss_refusals().is_empty() || !self.hard_refusals().is_empty() {
            return None;
        }
        let dir = self
            .dir_arg
            .as_ref()
            .map(|d| format!(" {}", d.display()))
            .unwrap_or_default(); // OK: no DIR given, none in the command
        Some(format!(
            "{VC} repo delete {}{} --force",
            self.root.display(),
            self.remotes_flag()
                .map(|f| format!(" {f}{dir}"))
                .unwrap_or_default() // OK: no remotes flag, none in the command
        ))
    }

    /// One repo's origin, removed or kept and why.
    fn origin_line(&self, r: &Repo) -> String {
        match (&r.origin, self.remotes_flag().is_some()) {
            (Origin::Local(p), true) => {
                format!("  remove {}'s origin {}", r.label, p.display())
            }
            (Origin::Local(p), false) => {
                format!(
                    "  keep {}'s origin {}, --local-remotes removes it",
                    r.label,
                    p.display()
                )
            }
            (Origin::NotBare(p), _) => format!(
                "  keep {}'s origin {}, not a bare repo",
                r.label,
                p.display()
            ),
            (Origin::Url(u), _) => format!("  keep {}'s origin {u}, a URL", r.label),
            (Origin::Gone(p), _) => {
                format!("  {}'s origin {} is gone already", r.label, p.display())
            }
            (Origin::None, _) => format!("  {} has no origin", r.label),
        }
    }

    /// The lines that say what goes and what stays.
    pub fn lines(&self) -> Vec<String> {
        let mut out = vec![format!(
            "repo delete: the workspace at '{}'",
            self.root.display()
        )];
        if self.only_remotes {
            for r in &self.repos {
                out.push(self.origin_line(r));
            }
            out.push(format!(
                "  keep the work repo {}, its origins then naming nothing",
                self.root.display()
            ));
            return out;
        }
        match &self.link {
            Link::Ours(p) => out.push(format!("  remove the symlink {}", p.display())),
            Link::Absent => out.push("  no Claude Code symlink".to_string()),
            Link::Elsewhere(p, t) => out.push(format!(
                "  leave the symlink {}, pointing at {}, not this workspace",
                p.display(),
                t.display()
            )),
            Link::NotSymlink(p) => out.push(format!(
                "  leave {}, not a symlink: Claude Code's own",
                p.display()
            )),
        }
        for r in &self.repos {
            out.push(self.origin_line(r));
        }
        for r in self.repos.iter().filter(|r| r.outside) {
            out.push(format!(
                "  remove the {} repo {}",
                r.label,
                r.path.display()
            ));
        }
        out.push(format!(
            "  remove the work repo {}{}",
            self.root.display(),
            if self.repos.iter().any(|r| r.agent && !r.outside) {
                ", the agent repo inside it"
            } else {
                ""
            }
        ));
        if self.agent_session() {
            out.push("  the agent @ holds session data, which goes with it".to_string());
        }
        if self.force {
            for w in self.nowhere_else() {
                out.push(format!("  lost: {w}"));
            }
        }
        out
    }
}

/// Find the workspace, plan, print the plan, and, confirmed, remove
/// what it names.
pub fn delete(
    ctx: &mut Context,
    params: &DeleteParams,
    cwd: &Path,
    projects: &Path,
) -> Result<(), Box<dyn std::error::Error>> {
    if let Some(gone) = gone_workspace(params, cwd) {
        return delete_gone(ctx, params, &gone, cwd);
    }
    let plan = plan(params, cwd, projects)?;
    for line in plan.lines() {
        info!("{line}");
    }
    let refusals = plan.refusals();
    if !refusals.is_empty() {
        let rerun = plan
            .rerun()
            .map(|c| format!("\nto delete anyway: `{c}`"))
            .unwrap_or_default(); // OK: no command lifts a refusal that is not a loss
        return Err(format!(
            "repo delete: nothing is removed:\n  {}{rerun}",
            refusals.join("\n  ")
        )
        .into());
    }
    if params.dry_run {
        info!("repo delete: [dry-run] nothing is removed");
        return Ok(());
    }
    confirm(params.yes, ctx.stdin_is_tty)?;
    remove(&plan)?;
    if !plan.only_remotes && cwd.starts_with(&plan.root) {
        info!("repo delete: done, and this shell's directory is gone with it: `cd` out of it");
    } else {
        info!("repo delete: done");
    }
    Ok(())
}

/// PATH made absolute when it names nothing on disk and a remotes
/// flag was given: a workspace already gone, whose remotes are found
/// by name. `None` otherwise, the workspace then found as always.
fn gone_workspace(params: &DeleteParams, cwd: &Path) -> Option<PathBuf> {
    if !params.local_remotes && !params.only_local_remotes {
        return None;
    }
    let p = params.path.as_ref()?;
    let p = if p.is_absolute() {
        p.clone()
    } else {
        cwd.join(p)
    };
    (!p.exists()).then_some(p)
}

/// The bare repos `init --local-remotes` names for the workspace
/// `name` in `dir`, each with whether it is there and bare.
pub fn remotes_by_name(name: &str, dir: &Path) -> Vec<(PathBuf, Origin)> {
    [
        format!("{name}.git"),
        format!("{name}{}.git", crate::init::DEFAULT_AGENT_SUFFIX),
    ]
    .into_iter()
    .map(|f| {
        let path = dir.join(f);
        let origin = if !path.exists() {
            Origin::Gone(path.clone())
        } else if gix::open(&path).map(|r| r.is_bare()).unwrap_or(false) {
            // OK: unreadable is not bare
            Origin::Local(path.clone())
        } else {
            Origin::NotBare(path.clone())
        };
        (path, origin)
    })
    .collect()
}

/// Remove the remotes of a workspace already gone, `gone` where it
/// was. Nothing names them but the workspace's name, so they are
/// looked for as `init --local-remotes` names them, in the flag's DIR
/// or the user config's `[default] local-remotes`, each one found
/// listed before the question. Refused without `--force`, as any
/// delete of a remote is, and unless both are found, so a name that
/// fits one remote of another workspace removes nothing.
fn delete_gone(
    ctx: &mut Context,
    params: &DeleteParams,
    gone: &Path,
    cwd: &Path,
) -> Result<(), Box<dyn std::error::Error>> {
    let flag = if params.only_local_remotes {
        "--only-local-remotes"
    } else {
        "--local-remotes"
    };
    let name = gone.file_name().and_then(|n| n.to_str()).ok_or_else(|| {
        format!(
            "repo delete: '{}' has no name to find remotes by",
            gone.display()
        )
    })?;
    let dir = remotes_dir(params, cwd)?.ok_or_else(|| {
        format!(
            "repo delete: '{}' is gone, and its remotes are found by name in a directory none \
             names: give one, `{flag} <DIR>`, or set `[default] local-remotes` in the user config",
            gone.display()
        )
    })?;
    info!(
        "repo delete: the workspace at '{}' is gone, its remotes found by name in '{}'",
        gone.display(),
        dir.display()
    );
    let remotes = remotes_by_name(name, &dir);
    let mut found: Vec<&PathBuf> = Vec::new();
    for (path, origin) in &remotes {
        match origin {
            Origin::Local(_) => {
                info!("  remove {}", path.display());
                found.push(path);
            }
            Origin::NotBare(_) => info!("  keep {}, not a bare repo", path.display()),
            _ => info!("  no {}", path.display()),
        }
    }
    if found.is_empty() {
        return Err(format!(
            "repo delete: nothing is removed: no remote of '{name}' is in '{}', and `{flag} \
             <DIR>` names another directory",
            dir.display()
        )
        .into());
    }
    if found.len() != remotes.len() {
        return Err(format!(
            "repo delete: nothing is removed: a workspace's remotes are removed both or neither, \
             and {} of the {} named for '{name}' is a bare repo in '{}': what is there is removed \
             by hand",
            found.len(),
            remotes.len(),
            dir.display()
        )
        .into());
    }
    if !params.force {
        let remotes_dir = params
            .remotes_dir
            .as_ref()
            .map(|d| format!(" {}", d.display()))
            .unwrap_or_default(); // OK: none given, none in the command
        return Err(format!(
            "repo delete: nothing is removed:\n  {flag}: a remote is the pushed commits' other \
             copy, so removing it takes --force\nto delete anyway: `{VC} repo delete {} \
             {flag}{remotes_dir} --force`",
            gone.display()
        )
        .into());
    }
    if params.dry_run {
        info!("repo delete: [dry-run] nothing is removed");
        return Ok(());
    }
    confirm(params.yes, ctx.stdin_is_tty)?;
    for (i, path) in found.iter().enumerate() {
        std::fs::remove_dir_all(path).map_err(|e| {
            let left: Vec<String> = found[i..].iter().map(|p| p.display().to_string()).collect();
            format!(
                "repo delete: cannot remove {}: {e}. Left: {}. A second run removes the rest",
                path.display(),
                left.join(", ")
            )
        })?;
        debug!("repo delete: removed {}", path.display());
    }
    info!("repo delete: done");
    Ok(())
}

/// Ask before removing, unless `--yes`. With no terminal to ask, the
/// run is refused rather than hung, and a declined answer is an error,
/// so a script learns nothing was removed.
fn confirm(yes: bool, stdin_is_tty: bool) -> Result<(), Box<dyn std::error::Error>> {
    if yes {
        debug!("repo delete: --yes, not asked");
        return Ok(());
    }
    if !stdin_is_tty {
        return Err(
            "repo delete: asking requires a terminal (stdin is not interactive): --yes removes \
             without asking, nothing is removed"
                .into(),
        );
    }
    let answer = crate::common::prompt("repo delete: remove these? [y/N] ")?;
    let answer = answer.trim().to_ascii_lowercase();
    if answer != "y" && answer != "yes" {
        return Err(format!("repo delete: declined (got {answer:?}), nothing is removed").into());
    }
    Ok(())
}

/// Remove the plan's parts in its order: the symlink, so no Claude
/// Code session writes into a workspace half gone, the origins under
/// `--local-remotes`, an agent-repo outside the work-repo, and the
/// work-repo last, so a run that stops leaves the workspace findable
/// and a second run removes the rest. A failure names what is left.
pub fn remove(plan: &Plan) -> Result<(), Box<dyn std::error::Error>> {
    // Each step: what it is called, its path, and whether it is the
    // symlink, a file, rather than a directory.
    let mut steps: Vec<(String, PathBuf, bool)> = Vec::new();
    if let Link::Ours(p) = &plan.link
        && !plan.only_remotes
    {
        steps.push((format!("the symlink {}", p.display()), p.clone(), true));
    }
    if plan.remotes_flag().is_some() {
        for r in &plan.repos {
            if let Origin::Local(p) = &r.origin {
                steps.push((
                    format!("{}'s origin {}", r.label, p.display()),
                    p.clone(),
                    false,
                ));
            }
        }
    }
    for r in plan
        .repos
        .iter()
        .filter(|r| r.outside && !plan.only_remotes)
    {
        steps.push((
            format!("the {} repo {}", r.label, r.path.display()),
            r.path.clone(),
            false,
        ));
    }
    if plan.root.exists() && !plan.only_remotes {
        steps.push((
            format!("the work repo {}", plan.root.display()),
            plan.root.clone(),
            false,
        ));
    }
    for (i, (name, path, file)) in steps.iter().enumerate() {
        let done = if *file {
            std::fs::remove_file(path)
        } else {
            std::fs::remove_dir_all(path)
        };
        done.map_err(|e| {
            let left: Vec<&str> = steps[i..].iter().map(|(n, _, _)| n.as_str()).collect();
            format!(
                "repo delete: cannot remove {name}: {e}. Left: {}. A second run removes the rest",
                left.join(", ")
            )
        })?;
        debug!("repo delete: removed {name}");
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A path is local in its three spellings, and a URL is not.
    #[test]
    fn an_origin_is_local_when_it_is_a_path() {
        let repo = Path::new("/w/ws");
        assert_eq!(
            local_path("/r/ws.git", repo),
            Some(PathBuf::from("/r/ws.git"))
        );
        assert_eq!(
            local_path("file:///r/ws.git", repo),
            Some(PathBuf::from("/r/ws.git"))
        );
        assert_eq!(
            local_path("../r/ws.git", repo),
            Some(PathBuf::from("/w/ws/../r/ws.git"))
        );
        assert_eq!(local_path("https://github.com/o/ws.git", repo), None);
        assert_eq!(local_path("git@github.com:o/ws.git", repo), None);
    }

    /// A plan over one work repo with a local origin, clean or
    /// holding an unpushed commit.
    fn plan_of(unpushed: bool, local_remotes: bool, force: bool) -> Plan {
        Plan {
            root: PathBuf::from("/w/ws"),
            repos: vec![Repo {
                label: "work".to_string(),
                agent: false,
                path: PathBuf::from("/w/ws"),
                outside: false,
                origin: Origin::Local(PathBuf::from("/r/ws.git")),
                dirty_at: false,
                unpushed: if unpushed {
                    vec!["abc123".to_string()]
                } else {
                    Vec::new()
                },
            }],
            link: Link::Absent,
            local_remotes,
            only_remotes: false,
            remotes_dir: Some(PathBuf::from("/r")),
            dir_arg: None,
            force,
        }
    }

    /// `--only-local-remotes` takes `--force` whatever the workspace
    /// holds, its unpushed work no refusal since the workspace stays,
    /// and its plan removes the origin and keeps the work repo.
    #[test]
    fn only_local_remotes_takes_force_and_keeps_the_workspace() {
        let mut p = plan_of(true, false, false);
        p.only_remotes = true;
        assert_eq!(p.refusals().len(), 1);
        assert!(p.refusals()[0].starts_with("--only-local-remotes:"));
        assert_eq!(
            p.rerun().as_deref(),
            Some("vc-x1 repo delete /w/ws --only-local-remotes --force")
        );
        p.force = true;
        assert!(p.refusals().is_empty());
        let lines = p.lines();
        assert!(lines.iter().any(|l| l.contains("remove work's origin")));
        assert!(lines.iter().any(|l| l.contains("keep the work repo /w/ws")));
        assert!(!lines.iter().any(|l| l.contains("lost:")));
    }

    /// Unpushed work refuses and names `--force`, which lifts it and
    /// lists the work as lost, and a clean workspace refuses nothing.
    #[test]
    fn force_lifts_the_refusal_of_work_nowhere_else() {
        assert!(plan_of(false, false, false).refusals().is_empty());
        assert_eq!(plan_of(false, false, false).rerun(), None);

        let p = plan_of(true, false, false);
        assert_eq!(p.refusals().len(), 1);
        assert!(p.refusals()[0].contains("--force deletes it anyway"));
        assert_eq!(
            p.rerun().as_deref(),
            Some("vc-x1 repo delete /w/ws --force")
        );
        assert!(!p.lines().iter().any(|l| l.contains("lost:")));

        let p = plan_of(true, false, true);
        assert!(p.refusals().is_empty());
        assert!(p.lines().iter().any(|l| l.contains("lost: work: 1 commit")));
    }

    /// `--local-remotes` is refused without `--force`, a clean
    /// workspace included, and the command to run again keeps it.
    #[test]
    fn local_remotes_takes_force_always() {
        let p = plan_of(false, true, false);
        assert_eq!(p.refusals().len(), 1);
        assert!(p.refusals()[0].contains("removing it takes --force"));
        assert_eq!(
            p.rerun().as_deref(),
            Some("vc-x1 repo delete /w/ws --local-remotes --force")
        );
        assert_eq!(plan_of(true, true, false).refusals().len(), 2);
        assert!(plan_of(true, true, true).refusals().is_empty());
    }

    /// An origin outside the remotes' directory, or with no directory
    /// named, is refused under a remotes flag, `--force` lifting
    /// nothing, and without the flag it is no refusal. A DIR typed is
    /// in the command to run again.
    #[test]
    fn an_origin_outside_the_directory_is_refused() {
        for force in [false, true] {
            let mut p = plan_of(false, true, force);
            p.remotes_dir = Some(PathBuf::from("/elsewhere"));
            assert!(p.refusals().iter().any(
                |r| r.contains("is not in '/elsewhere'") && r.contains("`--local-remotes /r`")
            ));
            assert_eq!(p.rerun(), None);
            p.remotes_dir = None;
            assert!(
                p.refusals()
                    .iter()
                    .any(|r| r.contains("names no directory"))
            );
            assert_eq!(p.rerun(), None);
        }
        let mut p = plan_of(false, false, false);
        p.remotes_dir = None;
        assert!(p.refusals().is_empty());

        let mut p = plan_of(false, true, false);
        p.dir_arg = Some(PathBuf::from("/r"));
        assert_eq!(
            p.rerun().as_deref(),
            Some("vc-x1 repo delete /w/ws --local-remotes /r --force")
        );
    }

    /// A URL origin under `--local-remotes` is refused with or without
    /// `--force`, and no command to run again is named.
    #[test]
    fn force_lifts_no_url_refusal() {
        for force in [false, true] {
            let mut p = plan_of(false, true, force);
            p.repos[0].origin = Origin::Url("https://example.invalid/o/ws.git".to_string());
            assert!(
                p.refusals()
                    .iter()
                    .any(|r| r.contains("which delete never touches"))
            );
            assert_eq!(p.rerun(), None);
        }
    }
}
